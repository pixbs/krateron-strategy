//! The end of a match. A win: how well it went, a coin and what the planet gives. A loss: why.

use kit::column::{self, Column, Piece, Tag};
use kit::sprite::{Paint, Sheet, Sprite};
use kit::{Picture, Tone, motion, plate, text};
use planet::Frame as Free;
use planet::build::marks::Marks;
use rules::{Command, Cover, FREE, Figure, Goal, Level, Mood, Say, Side, State, planets};

use super::figure::{self, Turns};
use super::hud::Zones;
use super::stage::{Room, Stage};
use crate::match_::{Match, PLAYER, begin, find, played};
use crate::place::{Frame, Go, Place, Shared};
use crate::save::Win;
use crate::scenes::Scene;
use crate::score::{Row, Score};
use crate::sound::Sound;
use crate::{Control, Input, Key};

/// Low enough that nothing of a column is seen.
const AWAY: i32 = -70;
/// Milliseconds until the columns stand and the first row comes.
const STAND: f64 = 250.0;
/// Milliseconds from one row to the next.
const ROW: f64 = 250.0;
/// Milliseconds the coin falls, `motion::sink`, and from how high.
const FALL: f64 = 120.0;
const HIGH: i32 = 40;
/// Milliseconds the sign that a tap goes on is there, then away.
const BLINK: f64 = 500.0;
/// Between two plates.
const GAP: i32 = 4;
/// How high the plate of the score is, and that of the gift at least.
const PLATE: i32 = 62;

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
    Map,
    Title,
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

/// What stands beside the score.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Prize {
    Coins(u32),
    /// No coin twice: the best score so far.
    Best(u32),
}

/// The end of a match, below the planet as it stands then.
pub(crate) struct Ending {
    /// `Level::id`.
    level: u32,
    hard: bool,
    name: String,
    winner: Side,
    state: State,
    /// Won: how it went. Without a prize the rows only count.
    score: Option<(Score, Option<Prize>)>,
    /// The good number of turns.
    par: Option<u32>,
    gift: Option<Gift>,
    /// Lost: why.
    why: String,
    /// What is said, one after the other. None: nobody is here.
    says: Option<Vec<Say>>,
    said: usize,
    turns: Turns,
    /// From left to right, the last one has the ring.
    items: Vec<Item>,
    /// Whether the planet has been told.
    told: bool,
    /// Milliseconds since it began, and since the columns can come.
    ms: f64,
    stood: f64,
    held: Option<(u32, Item, bool)>,
    over: Option<Item>,
}

/// What a planet gives, as its plate shows it.
pub(crate) struct Gift {
    pub stands: &'static Sprite,
    sign: Option<&'static Sprite>,
    side: Side,
    pub name: &'static str,
    pub line: &'static str,
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

/// By the word in `Level::gives`. The end gives nothing to use.
pub(crate) fn gift(word: &str) -> Option<Gift> {
    let thing = |sheet, stands, name, line| {
        Some(Gift { stands: sprite(sheet, stands), sign: None, side: PLAYER, name, line })
    };
    let part = |sheet: Sheet, sign, name, line| {
        let gift = thing(Sheet::Tiles, "plain", name, line)?;
        Some(Gift { sign: Some(sprite(sheet, sign)), ..gift })
    };
    match word {
        "rank2" => {
            thing(Sheet::Units, "unit-2", "Rank 2", "Raise a unit. It takes rank 1, drills and bases.")
        }
        "rank3" => thing(Sheet::Units, "unit-3", "Rank 3", "It takes everything, and eats 1 ore a turn."),
        "panels" => thing(Sheet::Tiles, "panels", "Panels", "Build panels. They give 2 energy a turn."),
        "crossing" => {
            thing(Sheet::Figures, "skill-crossing", "Crossing", "Units step over one tile of water.")
        }
        "again" => thing(Sheet::Figures, "skill-again", "Again", "A unit moves once more for 3 energy."),
        "drill" => thing(Sheet::Tiles, "drill", "Drill", "Build drills. They turn 3 energy into 2 ore."),
        "harvest" => thing(Sheet::Figures, "skill-harvest", "Harvest", "Clearing spires pays 2 ore."),
        "deep" => thing(Sheet::Figures, "skill-deep", "Deep drill", "Each drill gives 3 ore instead of 2."),
        "tower" => {
            thing(Sheet::Figures, "tower", "Tower", "Guards its tile and those beside it, like rank 1.")
        }
        "high" => {
            thing(Sheet::Figures, "high-tower", "High tower", "Raise a tower. Only rank 3 walks past it.")
        }
        "free" => part(Sheet::SignsBig, "planets", "Free", "Planets without a name."),
        "size6" => part(Sheet::LettersBig, "6", "Size 6", "Size 6 in free play."),
        "rivals3" => part(Sheet::LettersBig, "3", "3 rivals", "A third rival in free play."),
        "sharp3" => {
            let gift = thing(Sheet::Units, "unit-3", "Sharp", "The sharpest rivals in free play.")?;
            Some(Gift { side: Side::Blue, ..gift })
        }
        _ => None,
    }
}

/// What the guide says of himself, on every planet.
fn guide(mood: Mood, words: String) -> Say {
    Say { moment: String::new(), who: Figure::GUIDE, mood, words }
}

/// What would have given more: the row that took most.
fn more(score: &Score, par: u32) -> Option<String> {
    let Score { turns, units, bases } = *score;
    let what = match turns.less.max(units.less).max(bases.less) {
        0 => return None,
        most if most == turns.less => format!("In {par} turns"),
        most if most == bases.less => "With no base lost".to_owned(),
        _ => "With no unit lost".to_owned(),
    };
    Some(format!("{what} it is worth more."))
}

/// Why the match is lost, and what to do better: `docs/play.md`, "Who speaks".
fn lesson(game: &Match, winner: Side) -> (String, &'static str) {
    let (state, tally) = (game.state(), game.tally());
    let alive = state.tiles.iter().any(|tile| tile.side == Some(PLAYER) && tile.cover == Cover::Base);
    let why = if alive {
        let name = ["Red", "Yellow", "Green", "Blue"][winner as usize];
        let (percent, turns) = match state.goal {
            Goal::Land { percent, turns } => (percent, turns),
            // R-VIC-03.
            Goal::Energy(_) | Goal::Ore(_) => (60, 3),
        };
        let land = state.tiles.iter().filter(|tile| tile.land).count();
        let wanted = (percent as usize * land).div_ceil(100);
        let long = if turns > 1 { format!(" for {turns} turns") } else { String::new() };
        format!("{name} held {wanted} of {land} tiles{long}.")
    } else {
        // The land that fell with the base belongs to nobody. Who took it stands on the last one that has a side.
        let taken = game.lost().land.iter().rfind(|at| state.tiles[**at].side.is_some());
        let rank = taken.and_then(|at| state.tiles[*at].unit).map_or(2, |unit| unit.rank as u32);
        format!("Turn {}: rank {rank} took your last base.|No free tile was left for a new one.", tally.turns)
    };
    let better = match () {
        () if tally.dark >= 2 => "Your units starved. Count the energy before you buy.",
        () if !alive => "He came past rank 1. Keep a rank 2 beside the base, or strike first.",
        () if tally.bought[winner as usize] > tally.bought[PLAYER as usize] => {
            "He had more units. Each one takes a tile a turn."
        }
        () if tally.ore >= 5 => "You kept your ore. In the store it does nothing.",
        () => "He was faster. Look at the whole planet and take the empty side first.",
    };
    (why, better)
}

/// Where the parts stand: `docs/interface/win-phone.png` and `win-desktop.png`.
struct Plan {
    /// Of the plates.
    x: i32,
    width: i32,
    /// The upper edge of the first plate, and of the second.
    first: i32,
    second: i32,
    /// Whether the name has a line of its own.
    two: bool,
    small: bool,
    /// The middle of the planet and its size.
    planet: [i32; 3],
}

impl Ending {
    fn new(level: &Level, winner: Side, state: State) -> Self {
        Self {
            level: level.id,
            hard: false,
            name: level.title.clone(),
            winner,
            state,
            score: None,
            par: None,
            gift: None,
            why: String::new(),
            says: None,
            said: 0,
            turns: Turns::first(),
            items: Vec::new(),
            told: false,
            ms: 0.0,
            stood: 0.0,
            held: None,
            over: None,
        }
    }

    /// The end of the match that is played, None as long as nobody has won. A win is saved here.
    pub fn of(shared: &mut Shared) -> Option<Self> {
        let game = shared.save.playing.as_ref()?;
        let (winner, hard) = (game.winner()?, game.is_hard());
        let level = find(&shared.levels, game.level())?;
        if winner != PLAYER {
            shared.output.sounds.push(Sound::Loss);
            return Some(Self::lost(level, game, winner));
        }
        let state = game.state().clone();
        let first = !shared.save.has_played(level);
        let win = shared.save.win(level)?;
        let best = if hard { &shared.save.hard } else { &shared.save.best };
        let best = best.get(&level.id).copied().unwrap_or_default();
        let coin = !shared.save.hard.contains_key(&level.id);
        let ending = Self::won(level, state, win, hard, best, coin, first);
        shared.output.save = Some(shared.save.to_string());
        shared.output.sounds.push(Sound::Win);
        Some(ending)
    }

    /// `best`: the score that is kept. `coin`: whether a hard win still gives one. `first`: it was not won before.
    fn won(level: &Level, state: State, win: Win, hard: bool, best: u32, coin: bool, first: bool) -> Self {
        let level = played(level, hard);
        let prize = if win.coins > 0 { Prize::Coins(win.coins) } else { Prize::Best(best) };
        let last = win.gives == Some("end");
        let mut items = vec![Item::Again];
        // Again is hard already after a hard one.
        items.extend(level.hard.is_some().then_some(Item::Hard { coin }));
        items.extend((level.id >= FREE).then_some(Item::Other));
        items.push(if last { Item::Title } else { Item::Map });
        let says = || level.says.iter().filter(|say| first && say.moment == "win").cloned();
        Self {
            score: Some((win.score, level.par.map(|_| prize))),
            hard,
            par: level.par,
            gift: win.gives.and_then(gift),
            says: level.par.map(|par| {
                let more = more(&win.score, par).map(|words| guide(Mood::Glad, words));
                more.into_iter().chain(says()).collect()
            }),
            items,
            ..Self::new(level, PLAYER, state)
        }
    }

    fn lost(level: &Level, game: &Match, winner: Side) -> Self {
        let (why, better) = lesson(game, winner);
        let says = level.says.iter().filter(|say| say.moment == "loss").cloned();
        Self {
            hard: game.is_hard(),
            why,
            says: Some(says.chain([guide(Mood::Low, better.to_owned())]).collect()),
            items: vec![Item::Map, Item::Easier, Item::Again],
            ..Self::new(level, winner, game.state().clone())
        }
    }

    /// Whether there is more to say: then a tap goes on, and no column stands.
    fn talks(&self) -> bool {
        self.says.as_ref().is_some_and(|says| self.said + 1 < says.len())
    }

    /// When all rows stand, the coin falls. When it lies there, the rest comes.
    fn coin(&self) -> f64 {
        if self.score.is_some() { STAND + 3.0 * ROW } else { STAND }
    }

    /// Milliseconds until all stands there.
    fn long(&self) -> f64 {
        self.coin() + if self.score.is_some() { FALL } else { 0.0 }
    }

    fn plan(&self, zones: &Zones) -> Plan {
        let up = column::up(zones.big, zones.bottom);
        let low = zones.height - up - 40;
        let gift = self.gift.as_ref().map_or(PLATE, Gift::high);
        let (x, width) =
            if zones.upright { (4, zones.width - 8) } else { (zones.width / 2 - 26, zones.width / 2 + 20) };
        let wide = text::width(&self.line(), true) > if zones.upright { zones.width - 20 } else { width };
        // Lying, a second row would take the room of the words below: there a long line has small letters.
        let (two, small) = (wide && zones.upright, wide && !zones.upright);
        let head = if two { 26 } else { 0 };
        if zones.upright {
            // Four rows of words have room below the plates.
            let second = low - 68 - gift;
            let first = if self.gift.is_some() { second - GAP - PLATE } else { low - 166 };
            let (top, bottom) = (zones.top + 27 + head, first - 13);
            let size = (bottom - top).min(194);
            return Plan {
                x,
                width,
                first,
                second,
                two,
                small,
                planet: [zones.width / 2, (top + bottom) / 2, size],
            };
        }
        let first = 34 + head;
        let size = low - 78;
        Plan {
            x,
            width,
            first,
            second: first + PLATE + GAP,
            two,
            small,
            planet: [zones.width / 4 - 8, 31 + size / 2, size],
        }
    }

    /// All of the picture, so nothing is cut off while the camera goes out. The planet lies in what is left free.
    fn room(&self, zones: &Zones) -> Room {
        let [x, y, size] = self.plan(zones).planet;
        let (above, below) = (y - size / 2, zones.height - y - (size + 1) / 2);
        // As much on both sides of the planet.
        let width = 2 * x.max(zones.width - x);
        let frame = Free {
            width: width as usize,
            height: zones.height as usize,
            above: above.into(),
            below: below.into(),
            point: zones.points.into(),
        };
        Room { x: x - width / 2, y: 0, frame }
    }

    /// Goes on by some seconds. True if there is a new picture.
    pub fn step(&mut self, seconds: f64, shared: &mut Shared, stage: &mut Stage) -> bool {
        let zones = Zones::new(&shared.screen);
        let blink = self.blinks();
        let rises = self.ms <= self.long() || self.stood <= STAND;
        let ms = if shared.still { f64::INFINITY } else { seconds * 1000.0 };
        self.ms += ms;
        let (all, says) = (self.ms > self.long(), self.says.as_ref());
        let say = says.and_then(|says| says.get(self.said));
        let who = say.map_or(Figure::GUIDE, |say| say.who);
        let speaks = says.is_some()
            && self.turns.step(&mut shared.output, seconds, shared.still, who, say.filter(|_| all));
        if !self.talks() {
            self.stood += ms;
        }
        if !self.told {
            stage.show(&self.state, &Marks::default());
            stage.step(0.0, self.room(&zones), shared.still);
            stage.out();
            self.told = true;
        }
        stage.step(seconds, self.room(&zones), shared.still) || rises || speaks || blink != self.blinks()
    }

    /// Whether the sign that a tap goes on is there now.
    fn blinks(&self) -> bool {
        self.talks() && (self.ms.is_infinite() || ((self.ms / BLINK) as u64).is_multiple_of(2))
    }

    /// Seconds until the next step is wanted.
    pub fn next(&self, shared: &Shared, stage: &Stage) -> Option<f64> {
        if self.ms <= self.long() || !self.talks() && self.stood <= STAND {
            return Some(1.0 / 60.0);
        }
        let speaks = self.says.as_ref().and_then(|_| self.turns.next(shared.still));
        let blink = (self.talks() && !shared.still).then(|| (BLINK - self.ms % BLINK) / 1000.0);
        stage.next().into_iter().chain(blink).chain(speaks).reduce(f64::min)
    }

    /// All but the planet, over it.
    pub fn draw(&mut self, picture: &mut Picture, zones: &Zones, still: bool) {
        let plan = self.plan(zones);
        let y = if zones.upright { zones.top + 2 } else { 10 };
        let line = self.line();
        let lines = if plan.two { vec![self.name.as_str(), self.rest()] } else { vec![line.as_str()] };
        for (line, y) in lines.into_iter().zip([y, y + 26]) {
            if zones.upright {
                text::centred(picture, line, zones.width / 2, y, true, Tone::Night);
            } else {
                text::line(
                    picture,
                    line,
                    plan.x,
                    y + if plan.small { 6 } else { 0 },
                    !plan.small,
                    Tone::Night,
                );
            }
        }
        let all = self.ms > self.long();
        if let Some((score, prize)) = &self.score {
            self.draw_score(picture, &plan, score, *prize);
        } else {
            let room = plan.width - 18;
            let high = text::rows(&self.why, room) * text::line_height(false) + 12;
            plate::plate(picture, [plan.x, plan.first, plan.width, high]);
            text::words(picture, &self.why, plan.x + 9, plan.first + 7, room, Tone::Night);
        }
        if let Some(gift) = self.gift.as_ref().filter(|_| all) {
            gift.draw(picture, &plan);
        }
        let up = column::up(zones.big, zones.bottom);
        if let Some(says) = &self.says {
            let say = says.get(self.said);
            let who = say.map_or((Figure::GUIDE, Mood::Glad), |say| (say.who, say.mood));
            let (words, blinks) = (say.filter(|_| all && self.turns.stands()), self.blinks());
            self.turns.draw(picture, zones, who, words, [false, still]);
            if let Some(say) = words {
                self.turns.say(picture, zones, say, true, blinks);
            }
        }
        for (i, (item, x, height)) in self.stands(zones).into_iter().enumerate() {
            let touch = match self.held {
                Some((_, held, true)) if item == held => column::PRESSED,
                _ if self.over == Some(item) => column::OVER,
                _ => 0,
            };
            let at = AWAY + motion::rise(self.stood - motion::RISE_NEXT * i as f64, height - AWAY) + touch;
            item.column(zones, i + 1 == self.items.len(), up).draw(picture, x, at);
        }
    }

    /// Three rows with what they took from 100, the score, and the coin or the best.
    fn draw_score(&self, picture: &mut Picture, plan: &Plan, score: &Score, prize: Option<Prize>) {
        let Plan { x, width, first: y, .. } = *plan;
        plate::plate(picture, [x, y, width, PLATE]);
        let edge = if prize.is_some() { x + width - 110 } else { x + width - 9 };
        let mut points = 100;
        for (i, (what, row)) in self.rows(score).into_iter().enumerate() {
            let since = self.ms - STAND - ROW * i as f64;
            if since < 0.0 {
                break;
            }
            let y = y + 9 + 17 * i as i32;
            text::line(picture, &what, x + 9, y, false, Tone::Night);
            let less = if prize.is_none() {
                row.count.to_string()
            } else if row.less > 0 {
                format!("-{}", row.less)
            } else {
                "0".to_owned()
            };
            text::line(picture, &less, edge - text::width(&less, false), y, false, Tone::Night);
            points -= (f64::from(row.less) * (since / ROW).min(1.0)) as i32;
        }
        let Some(prize) = prize else { return };
        for at in [102, 51] {
            picture.fill(x + width - at, y, 1, PLATE, Tone::Night);
        }
        let mut cell = |middle: i32, word: &str, number: Option<i32>| {
            text::centred(picture, word, middle, y + 9, false, Tone::Night);
            if let Some(number) = number {
                text::centred(picture, &number.to_string(), middle, y + 27, true, Tone::Night);
            }
        };
        cell(x + width - 76, "Score", Some(points.max(10)));
        let middle = x + width - 25;
        match prize {
            Prize::Best(best) => cell(middle, "Best", Some(best as i32)),
            Prize::Coins(coins) => {
                cell(middle, if coins == 1 { "Coin" } else { "Coins" }, None);
                let (falls, step) = (self.ms - self.coin(), 19);
                for i in 0..coins as i32 {
                    let left = middle - 11 - step * (coins as i32 - 1) / 2 + step * i;
                    if falls < 0.0 {
                        sprite(Sheet::SignsBig, "coin-none").draw(picture, left, y + 26, Paint::default());
                    } else {
                        let high = motion::sink(falls, HIGH);
                        sprite(Sheet::SignsBig, "coin").draw(picture, left, y + 26 - high, Paint::default());
                    }
                }
            }
        }
    }

    /// The words of each row, and what it counts.
    fn rows(&self, score: &Score) -> [(String, Row); 3] {
        let Score { turns, units, bases } = *score;
        // Without a score the numbers stand at the right.
        let number = |count: u32| if self.par.is_some() { format!(" {count}") } else { String::new() };
        let good = self.par.map_or(String::new(), |par| format!(", good is {par}"));
        [
            (format!("Turns{}{good}", number(turns.count)), turns),
            (format!("Units lost{}", number(units.count)), units),
            (format!("Bases lost{}", number(bases.count)), bases),
        ]
    }

    /// The columns from left to right: where each stands and how high.
    fn stands(&self, zones: &Zones) -> Vec<(Item, i32, i32)> {
        let up = column::up(zones.big, zones.bottom);
        let count = self.items.len();
        let stand = |(i, item): (usize, &Item)| {
            let x = zones.width - (count - i) as i32 * column::WIDTH;
            (*item, x, if i + 1 == count { up } else { up - 5 })
        };
        self.items.iter().enumerate().map(stand).filter(|_| !self.talks()).collect()
    }

    fn items(&self, zones: &Zones) -> Vec<(Item, column::Place)> {
        let stands = self.stands(zones).into_iter();
        stands.map(|(item, x, height)| (item, column::place(&zones.floor(), x, height))).collect()
    }

    pub fn input(&mut self, shared: &mut Shared, input: Input) -> Ended {
        let zones = Zones::new(&shared.screen);
        if matches!(input, Input::Press { .. } | Input::Key(_)) {
            if self.ms <= self.long() {
                // The first tap shows all at once and does nothing else.
                self.ms = self.long() + 1.0;
                self.turns.stand();
                self.turns.tell();
                if !self.talks() {
                    self.stood = STAND + 1.0;
                }
                return Ended::Held;
            }
            if self.turns.tells() {
                // On the last plate a tap on a column does what it says.
                self.turns.tell();
                if self.talks() || input == Input::Key(Key::Accept) {
                    return Ended::Held;
                }
            }
            if self.talks() {
                let says = self.says.iter().flatten().skip(self.said).take(2).collect::<Vec<_>>();
                self.turns.go_on(says[0], says[1]);
                self.said += 1;
                return Ended::Held;
            }
        }
        let items = self.items(&zones);
        // A finger on two of them means the one in front.
        let under = |x, y| {
            let (x, y) = zones.pixel(x, y);
            let inside = |&&(_, [left, top, width, height]): &&(Item, column::Place)| {
                (left..left + width).contains(&x) && (top..top + height).contains(&y)
            };
            items.iter().rfind(inside).map(|(item, _)| *item)
        };
        match input {
            Input::Press { id, x, y } => {
                self.over = None;
                match under(x, y) {
                    Some(item) if self.held.is_none() => self.held = Some((id, item, true)),
                    Some(_) => {}
                    None => return Ended::Past,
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
                return if self.score.is_some() { Ended::Go(Go::Map) } else { Ended::Pause };
            }
            _ => return Ended::Past,
        }
        Ended::Held
    }

    fn tap(&mut self, shared: &mut Shared, item: Item) -> Ended {
        shared.output.sounds.push(Sound::Tap);
        let begun = match item {
            Item::Map => false,
            Item::Title => return Ended::Go(Go::Title),
            Item::Other => {
                let next = rules::Free::of(self.level);
                let next = next.map(|free| rules::Free { planet: (free.planet + 1) % 10_000, ..free });
                shared.set_free(next);
                next.is_some_and(|next| begin(shared, next.number(), false, false))
            }
            Item::Hard { .. } => begin(shared, self.level, true, false),
            Item::Again | Item::Easier => begin(shared, self.level, self.hard, item == Item::Easier),
        };
        if begun { Ended::Begun } else { Ended::Go(Go::Map) }
    }

    /// What has the focus, then all that stands there to read.
    pub fn said(&self, zones: &Zones) -> Vec<String> {
        let now = self.items(zones).iter().position(|(item, _)| self.over == Some(*item));
        let mut said = vec![now.map_or(String::new(), |now| self.controls(zones).swap_remove(now).name)];
        said.push(self.line());
        if let Some((score, prize)) = &self.score {
            let rows = self.rows(score).map(|(what, row)| match prize {
                Some(_) => format!("{what}."),
                None => format!("{what} {}.", row.count),
            });
            said.push(rows.join(" "));
            said.extend(prize.map(|prize| match prize {
                Prize::Coins(coins) => format!("Score {}. Coins {coins}.", score.points()),
                Prize::Best(best) => format!("Score {}. Best {best}.", score.points()),
            }));
        } else {
            said.push(self.why.replace('|', " "));
        }
        said.extend(self.gift.as_ref().map(|gift| format!("You get {}. {}", gift.name, gift.line)));
        let say = self.says.as_ref().and_then(|says| says.get(self.said));
        said.extend(say.map(|say| format!("{}: {}", figure::name(say.who), say.words)));
        said
    }

    fn rest(&self) -> &'static str {
        ["is yours", "is yellow", "is green", "is blue"][self.winner as usize]
    }

    fn line(&self) -> String {
        format!("{} {}", self.name, self.rest())
    }

    pub fn controls(&self, zones: &Zones) -> Vec<Control> {
        let items = self.items(zones).into_iter();
        items.map(|(item, place)| Control { name: item.name().into(), place, on: true }).collect()
    }
}

impl Item {
    fn name(self) -> &'static str {
        match self {
            Item::Again => "Again",
            Item::Easier => "Easier, ore +5",
            Item::Hard { coin: true } => "Hard, coin +1",
            Item::Hard { coin: false } => "Hard",
            Item::Other => "Another planet",
            Item::Map => "Map",
            Item::Title => "Krateron",
        }
    }

    fn column(self, zones: &Zones, last: bool, light: i32) -> Column {
        let (sign, word) = match self {
            Item::Again => ("again", "Again"),
            Item::Easier => ("again", "Easier"),
            Item::Hard { .. } => ("hard", "Hard"),
            Item::Title => ("play", "Play"),
            Item::Other => ("play", "Next"),
            Item::Map => ("planets", "Map"),
        };
        let small = |name| Piece::sign(sprite(Sheet::Signs, name));
        let change = match self {
            Item::Easier => vec![Piece::text("+5"), small("ore-small").after(1)],
            Item::Hard { coin: true } => vec![Piece::text("+1"), small("coin").after(2)],
            _ => Vec::new(),
        };
        Column {
            sign: Some(sprite(Sheet::SignsBig, sign)),
            tag: (self != Item::Title).then(|| Tag { price: vec![Piece::small(word)], change }),
            ring: last,
            light: if last { light } else { 0 },
            ..Column::new(sprite(Sheet::Tiles, "plain"), zones.big)
        }
    }
}

impl Gift {
    /// Its plate is as high as what stands on it.
    fn high(&self) -> i32 {
        PLATE.max(self.stands.height + 6)
    }

    /// The thing on its column. `front` is the row of its front corner.
    pub fn top(&self, picture: &mut Picture, x: i32, front: i32) {
        let column = Column { sign: self.sign, side: self.side as u8, ..Column::new(self.stands, false) };
        column.top(picture, x, front);
    }

    fn draw(&self, picture: &mut Picture, plan: &Plan) {
        let Plan { x, width, second: y, .. } = *plan;
        let high = self.high();
        plate::plate(picture, [x, y, width, high]);
        self.top(picture, x + 5, y + high - 9);
        let y = y + (high - PLATE) / 2;
        text::line(picture, self.name, x + 66, y + 7, true, Tone::Night);
        text::words(picture, self.line, x + 66, y + 32, width - 74, Tone::Night);
    }
}

/// An end nobody has to play up to.
struct Shown {
    make: fn() -> Ending,
    end: Option<(Ending, Stage)>,
}

impl Shown {
    fn scene(make: fn() -> Ending) -> Box<dyn Place> {
        Box::new(Shown { make, end: None })
    }

    fn end(&mut self) -> &mut (Ending, Stage) {
        self.end.get_or_insert_with(|| {
            let ending = (self.make)();
            let stage = Stage::new(&ending.state);
            (ending, stage)
        })
    }
}

impl Place for Shown {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        self.end().0.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let (ending, stage) = self.end();
        let fresh = ending.step(seconds, shared, stage) || shared.stale;
        if fresh {
            picture.tones.fill(Tone::Glacier);
            stage.draw(picture);
            ending.draw(picture, &Zones::new(&shared.screen), shared.still);
        }
        Frame { fresh, next: ending.next(shared, stage), go: None::<Go> }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        self.end.as_ref().map_or(Vec::new(), |(ending, _)| ending.controls(&zones))
    }
}

/// Detunata, won in 11 turns with two units lost.
fn detunata(hard: bool, coins: u32, gives: Option<&'static str>, best: u32) -> Ending {
    let level = find(planets(), 40).expect("a planet of the map");
    let good = Level { par: Some(9), ..level.clone() };
    let score = Score::new(good.par, 11, 2, 0);
    // What Blue gets when nobody stops him, in the other colour.
    let mut state = idle(level).state().clone();
    for tile in &mut state.tiles {
        let sides = [tile.side.as_mut(), tile.unit.as_mut().map(|unit| &mut unit.side)];
        sides
            .into_iter()
            .flatten()
            .for_each(|side| *side = if *side == PLAYER { Side::Blue } else { PLAYER });
    }
    // As the hard one says it: it has no harder one.
    let good = Level { hard: good.hard.filter(|_| !hard), ..good };
    Ending::won(&good, state, Win { score, coins, gives }, hard, best, !hard, gives.is_some())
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
    let score = Score::new(None, 14, 3, 0);
    let coins = if gives.is_some() { level.coins } else { 0 };
    Ending::won(level, level.first.clone(), Win { score, coins, gives }, false, 91, true, gives.is_some())
}

fn lost(id: u32) -> Ending {
    let level = find(planets(), id).expect("a planet of the map");
    let game = idle(level);
    Ending::lost(level, &game, game.winner().unwrap_or(Side::Blue))
}

pub(crate) const SCENES: &[Scene] = &[
    ("win", || Shown::scene(|| detunata(false, 1, Some("tower"), 83))),
    ("win-again", || Shown::scene(|| detunata(false, 0, None, 92))),
    ("win-hard", || Shown::scene(|| detunata(true, 1, None, 83))),
    ("win-free", || {
        Shown::scene(|| quick(&rules::Free::of(4_110_007).expect("a free planet").level(), None))
    }),
    ("win-last", || Shown::scene(|| quick(planets().last().expect("the map has planets"), Some("end")))),
    ("loss", || Shown::scene(|| lost(40))),
    ("loss-base", || Shown::scene(|| lost(33))),
    ("loss-two", || {
        Shown::scene(|| {
            let words = "Please come again. We keep your place.".to_owned();
            let machine = Say { who: Figure::Machine, ..guide(Mood::Calm, words) };
            let mut ending = lost(40);
            ending.says.get_or_insert_default().insert(0, machine);
            ending
        })
    }),
];

#[cfg(test)]
mod tests {
    use rules::{Free, campaign, read_levels};

    use super::*;
    use crate::Screen;

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };
    const DESKTOP: Screen = Screen { width: 1440, height: 900, density: 1.0, covered: [0.0; 4] };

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
        ending.ms = 10_000.0;
        ending.stood = 10_000.0;
        let items = ending.items(&Zones::new(&PHONE));
        let [x, y, width, _] = items.iter().find(|(known, _)| *known == item).unwrap().1;
        // Three screen pixels for each of the picture, whose first row lies above the screen.
        let (x, y) = (((x + width / 2) * 3) as f32, ((y + 12) * 3) as f32);
        assert_eq!(ending.input(shared, Input::Press { id: 1, x, y }), Ended::Held);
        ending.input(shared, Input::Release { id: 1, x, y })
    }

    #[test]
    fn a_coin_and_a_gift_come_once_and_a_hard_win_brings_the_second_coin() {
        let mut shared = Shared::new(None);
        let level = planet(31);
        let mut end = |hard| {
            let ending = ended(&mut shared, level, hard, PLAYER);
            assert!(shared.output.save.as_ref().unwrap().starts_with(&shared.save.to_string()));
            let words = ending.says.as_ref().unwrap().len();
            (ending.score.unwrap().1.unwrap(), ending.gift.map(|gift| gift.name), words, ending.items)
        };
        let items = |coin| vec![Item::Again, Item::Hard { coin }, Item::Map];
        assert_eq!(end(false), (Prize::Coins(1), Some("Rank 2"), 1, items(true)));
        assert_eq!(end(false), (Prize::Best(100), None, 0, items(true)));
        assert_eq!(end(true), (Prize::Coins(1), None, 0, vec![Item::Again, Item::Map]));
        assert_eq!(end(false), (Prize::Best(100), None, 0, items(false)));
    }

    #[test]
    fn the_first_tap_shows_all_and_the_second_goes_on() {
        let mut shared = Shared::new(None);
        let mut ending = ended(&mut shared, planet(31), false, PLAYER);
        assert_eq!(ending.input(&mut shared, Input::Press { id: 1, x: 0.0, y: 0.0 }), Ended::Held);
        assert!(ending.ms > ending.long());
        assert_eq!(press(&mut ending, &mut shared, Item::Map), Ended::Go(Go::Map));
        assert_eq!(press(&mut ending, &mut shared, Item::Hard { coin: true }), Ended::Begun);
        assert!(shared.save.playing.as_ref().unwrap().is_hard());

        let mut ending = ended(&mut shared, &campaign()[0], false, PLAYER);
        assert_eq!(press(&mut ending, &mut shared, Item::Map), Ended::Go(Go::Map), "a level of 1.1 too");
    }

    #[test]
    fn a_story_ends_at_the_first_win_and_the_rival_speaks_first_at_a_loss() {
        let say =
            |moment: &str, words: &str| Say { moment: moment.into(), ..guide(Mood::Calm, words.into()) };
        let says = vec![say("loss", "Come again."), say("win", "It is enough."), say("win", "Lights off.")];
        let level = Level { says, gives: None, ..planet(38).clone() };
        let mut shared = Shared::new(None);
        shared.levels.push(level.clone());
        let mut words = |winner| {
            let says = ended(&mut shared, &level, false, winner).says.unwrap();
            says.into_iter().map(|say| say.words).collect::<Vec<_>>()
        };
        let lost = words(Side::Blue);
        assert!(lost.len() == 2 && lost[0] == "Come again.", "{lost:?}");
        assert_eq!(words(PLAYER), ["It is enough.", "Lights off."]);
        assert_eq!(words(PLAYER), Vec::<String>::new());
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
                "level 1 Row\nplanet 3\nspread 0\ngoal land 60 turns 3\nrival blue short hostility 40\n\
                 land 0-19 {own}\nred {own}\nblue 13 15-18\nbase {own} 18\nblue rank2 13"
            );
            let game = idle(&read_levels(&level).unwrap()[0]);
            (lesson(&game, game.winner().unwrap()), game)
        };
        let ((why, better), game) = lost(14);
        assert_eq!(why, "Turn 1: rank 2 took your last base.|No free tile was left for a new one.");
        assert_eq!((game.tally().turns, game.tally().bases), (1, 1));
        assert!(better.starts_with("He came past rank 1."));

        let ((why, better), game) = lost(88);
        let state = game.state();
        let blue = state.tiles.iter().filter(|tile| tile.side == Some(Side::Blue)).count();
        assert_eq!(why, "Blue held 13 of 21 tiles for 3 turns.");
        assert!(blue >= 13 && state.streak[Side::Blue as usize] == 3, "{blue}");
        assert!(better.starts_with("He had more units."));
        assert!(game.tally().bought[Side::Blue as usize] > 0);
    }

    #[test]
    fn who_has_no_base_has_lost_though_two_rivals_go_on() {
        let state = "planet 3\nsides red yellow blue\nland 6 8 15 34 35 37 38 40-42 68\nred 68\nspires 68\n\
                     yellow 6 8\nblue 15 34 35\nbase 34 6\nturn 9 yellow";
        let mut shared = Shared::new(None);
        let level = Level { first: state.parse().unwrap(), ..campaign().swap_remove(15) };
        shared.save.playing = Some(Match::start(&level));
        assert_eq!(Ending::of(&mut shared).unwrap().line(), format!("{} is blue", level.title));
    }

    #[test]
    fn a_free_planet_leads_to_another_one() {
        let mut shared = Shared::new(None);
        let free = Free::of(4_119_999).unwrap();
        shared.set_free(Some(free));
        let mut ending = ended(&mut shared, &free.level(), false, PLAYER);
        assert!(ending.says.is_none() && ending.score.unwrap().1.is_none());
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
        let level = Level {
            says: ["Listen.", "All."]
                .map(|words| Say { moment: "win".into(), ..guide(Mood::Glad, words.into()) })
                .into(),
            ..planet(41).clone()
        };
        shared.levels.push(level.clone());
        let mut ending = ended(&mut shared, &level, false, PLAYER);
        let zones = Zones::new(&PHONE);
        assert!(ending.controls(&zones).is_empty());
        ending.input(&mut shared, Input::Key(Key::Accept));
        assert_eq!(ending.said(&zones).last().unwrap(), "Ring: Listen.");
        ending.input(&mut shared, Input::Key(Key::Accept));
        assert!(ending.said(&zones).last().unwrap().starts_with("Ring: All."));
        // The first one shows the letters that have not come yet.
        assert_eq!(ending.input(&mut shared, Input::Key(Key::Accept)), Ended::Held);
        assert_eq!(ending.input(&mut shared, Input::Key(Key::Accept)), Ended::Go(Go::Title));
    }

    #[test]
    fn the_words_have_room_below_every_gift() {
        for level in planets() {
            let ending = quick(level, level.gives.as_deref());
            assert!(ending.gift.is_some() == level.gives.is_some(), "{}", level.title);
            for screen in [PHONE, DESKTOP] {
                let zones = Zones::new(&screen);
                let plan = ending.plan(&zones);
                let gift = ending.gift.as_ref().map_or(PLATE, Gift::high);
                for words in ending.says.iter().flatten() {
                    let top = figure::place(&zones, words, true)[1] - figure::ABOVE;
                    assert!(top >= plan.second + gift, "{}: {words:?}", level.title);
                }
                let lines = ending.gift.as_ref().map_or(0, |gift| text::rows(gift.line, plan.width - 74));
                assert!(lines <= 2, "{}", level.title);
            }
        }
    }
}
