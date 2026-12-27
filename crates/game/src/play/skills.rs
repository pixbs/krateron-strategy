//! The skills: four chains of tiles, and a plate that shows what the one in hand does. They cover the planet.

use kit::column::{self, Column, Piece, State as Look, Tag};
use kit::plate::{framed, plate};
use kit::sprite::Sheet;
use kit::store::{Stock, store};
use kit::{Picture, Tone, bar, motion, text};
use rules::{Command, Side, Skill, TileId, learnable, planets, skill_price};

use super::Play;
use super::ending::{Gift, gift};
use super::hand::{self, Hand, RED};
use super::hud::{Zones, sprite};
use crate::match_::{Match, PLAYER};
use crate::scenes::Scene;
use crate::shown::Shown;
use crate::{Control, Input, Key};

/// Low enough that nothing of a column is seen.
const AWAY: i32 = -50;
/// Milliseconds until all columns have sunk, and until light has climbed to the next tile.
const SINKS: f64 = 120.0;
const CLIMBS: f64 = 400.0;
/// Skills in a chain, pixels between two chains, and from the front corner of a tile to its name.
const CHAIN: usize = 3;
const APART: i32 = 62;
const NAME: i32 = 6;

/// The base that pays, and its ore: the richest one.
pub(crate) fn payer(game: &Match) -> Option<(TileId, i32)> {
    let bases = game.answers().realms.iter().filter_map(|holding| holding.realm.base);
    bases.map(|base| (base, game.state().stores.get(&base).map_or(0, |store| store.ore))).max_by_key(|b| b.1)
}

/// What was found and can be learnt here.
fn found(game: &Match) -> &[Skill] {
    learnable(game.state(), PLAYER)
}

pub(crate) fn price(game: &Match, skill: Skill) -> i32 {
    skill_price(game.state(), PLAYER, skill)
}

/// The cheapest skill that is next in its chain, the first of them.
pub(crate) fn cheapest(game: &Match) -> Option<Skill> {
    let next = |skill: &Skill| !has(game, *skill) && skill.before().is_none_or(|before| has(game, before));
    found(game).iter().copied().filter(next).min_by_key(|skill| price(game, *skill))
}

fn has(game: &Match, skill: Skill) -> bool {
    game.state().learnt[PLAYER as usize].contains(&skill)
}

/// Its sign.
pub(crate) fn drawing(skill: Skill) -> &'static str {
    match skill {
        Skill::Rank2 => "rank-2",
        Skill::Guard => "guard",
        Skill::Rank3 => "rank-3",
        Skill::Panels => "energy",
        Skill::Crossing => "crossing",
        Skill::Again => "twice",
        Skill::Drill => "ore",
        Skill::Harvest => "harvest",
        Skill::Deep => "deep",
        Skill::Tower => "tower",
        Skill::High => "high-tower",
    }
}

/// Its thing, its name and what it does, as the planet that gives it says it.
fn about(skill: Skill) -> Gift {
    gift(&skill.to_string()).expect("every skill is given by a planet")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Learnt,
    Open,
    /// The ore that is there is not enough.
    Dear(i32),
    /// This one comes first.
    Closed(Skill),
    /// No planet has given it yet.
    Missing,
}

impl State {
    /// Its thing is seen in all its tones.
    fn is_lit(self) -> bool {
        matches!(self, Self::Learnt | Self::Open)
    }
}

fn state(game: &Match, skill: Skill) -> State {
    let ore = payer(game).map_or(0, |(_, ore)| ore);
    match skill.before() {
        _ if has(game, skill) => State::Learnt,
        _ if !found(game).contains(&skill) => State::Missing,
        Some(before) if !has(game, before) => State::Closed(before),
        _ if ore < price(game, skill) => State::Dear(ore),
        _ => State::Open,
    }
}

/// Why it cannot be learnt now.
fn why(game: &Match, skill: Skill) -> Option<String> {
    match state(game, skill) {
        State::Learnt | State::Open => None,
        State::Dear(ore) => Some(format!("Costs {} ore, you have {ore}.", price(game, skill))),
        State::Closed(before) => Some(format!("Learn {} first.", about(before).name)),
        State::Missing => {
            let word = skill.to_string();
            let gives = planets().iter().find(|planet| planet.gives.as_ref() == Some(&word))?;
            Some(format!("Found on planet {}.", gives.title))
        }
    }
}

/// What a touch did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Touched {
    /// They do not know this part.
    Past,
    Held,
    /// Another one is in hand.
    Chose,
    /// This cannot be learnt now.
    Refused,
    Learn(Command),
    Back,
}

/// A part under the finger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Tile(Skill),
    Back,
    Learn,
}

/// Where all stands, from `docs/interface.md`.
struct Plan {
    /// The middle of the first chain, and the front corner of its lowest tile.
    left: i32,
    low: i32,
    /// From one tile of a chain to the next.
    tier: i32,
    plate: column::Place,
    /// Where the column back stands.
    back: i32,
}

impl Plan {
    fn new(zones: &Zones) -> Self {
        // The upper end of the columns.
        let ice = zones.height - column::up(zones.big, zones.bottom) - 36;
        if zones.upright {
            let (low, tier, under) = if zones.low() { (186, 65, 24) } else { (232, 80, 42) };
            let low = zones.top + low;
            // What is left on a high screen stands half above and half below.
            let low = low + ((ice - low - 185) / 2).max(0);
            let y = low + under;
            let plate = [4, y, zones.width - 8, (ice - 4 - y).min(108)];
            return Self { left: 33 + (zones.width - 260) / 2, low, tier, plate, back: 0 };
        }
        let (aside, lower) = ((zones.width - 480).max(0) / 3, (zones.height - 300) / 2);
        let (x, y) = (262 + aside, (ice - 168).clamp(8, 32 + lower.max(0)));
        Self {
            left: 34 + aside,
            low: (262 + lower).min(zones.height - zones.bottom - 24),
            tier: 78,
            plate: [x, y, zones.width - 6 - x, (ice - 4 - y).min(164)],
            back: x,
        }
    }

    /// The middle of a tile, and its front corner.
    fn tile(&self, skill: Skill) -> (i32, i32) {
        let chain = (skill as usize / CHAIN) as i32;
        (self.left + chain * APART, self.low - (skill.tier() - 1) * self.tier)
    }

    /// Where a finger hits a tile: with its name, as wide as the chain.
    fn place(&self, skill: Skill) -> column::Place {
        let (middle, front) = self.tile(skill);
        [middle - APART / 2, front - 40, APART, 64]
    }
}

/// A column that comes and goes.
#[derive(Default)]
struct Lift {
    column: Option<Column>,
    from: i32,
    to: i32,
    /// Milliseconds since it set out.
    ms: f64,
}

impl Lift {
    fn away() -> Self {
        Self { from: AWAY, to: AWAY, ..Self::default() }
    }

    fn height(&self) -> i32 {
        let way = self.to - self.from;
        if way > 0 { self.from + motion::rise(self.ms, way) } else { self.to + motion::sink(self.ms, -way) }
    }

    /// Goes on. None: it sinks as it is. `later`: so long after the others it comes. True while it moves.
    fn step(&mut self, wanted: Option<(Column, i32)>, ms: f64, later: f64) -> bool {
        let to = wanted.as_ref().map_or(AWAY, |(_, height)| *height);
        if to != self.to {
            let late = if self.height() == AWAY { later } else { 0.0 };
            (self.from, self.to, self.ms) = (self.height(), to, -late);
        }
        self.ms += ms;
        let moves = self.height() != to;
        if wanted.is_some() || !moves {
            self.column = wanted.map(|(column, _)| column);
        }
        moves
    }

    fn draw(&self, picture: &mut Picture, x: i32, touch: i32) {
        if let Some(column) = &self.column {
            column.draw(picture, x, self.height() + touch);
        }
    }
}

/// The tree as it moves, and the finger on it. The default is not on the screen.
#[derive(Default)]
pub(crate) struct Tree {
    /// The skill in hand, as long as there is a tree.
    hand: Option<Skill>,
    /// It goes.
    goes: bool,
    /// Milliseconds since it was called, or began to go.
    ms: f64,
    /// The finger that is down, what it touched, and whether it is still there.
    held: Option<(u32, Spot, bool)>,
    /// The column under the mouse.
    over: Option<Spot>,
    /// The one in hand was learnt just now: what it cost, and for how many milliseconds light climbs.
    learnt: Option<(i32, f64)>,
    shaken: Option<f64>,
    back: Lift,
    learn: Lift,
    /// The small scene, and what it is about.
    shown: Option<(Skill, Shown)>,
    moves: bool,
}

impl Tree {
    /// Nothing happens where nothing can be learnt.
    pub fn open(&mut self, game: &Match) {
        *self = Self::with(cheapest(game).or(found(game).first().copied()));
    }

    fn with(hand: Option<Skill>) -> Self {
        Self { hand, back: Lift::away(), learn: Lift::away(), ..Self::default() }
    }

    pub fn close(&mut self) {
        (self.goes, self.ms, self.held, self.over) = (true, 0.0, None, None);
    }

    /// It answers.
    pub fn is_open(&self) -> bool {
        self.hand.is_some() && !self.goes
    }

    /// The screen is its own.
    pub fn is_there(&self) -> bool {
        self.hand.is_some()
    }

    /// The skill in hand, as long as it answers.
    pub fn in_hand(&self) -> Option<Skill> {
        self.hand.filter(|_| !self.goes)
    }

    /// The columns of the match have sunk: the planet is away.
    fn covers(&self) -> bool {
        self.goes || self.ms >= SINKS
    }

    /// Goes on by some seconds. True if there is something new to draw.
    pub fn step(&mut self, game: &Match, zones: &Zones, seconds: f64, still: bool) -> bool {
        let Some(skill) = self.hand else { return false };
        let ms = if still { f64::INFINITY } else { seconds * 1000.0 };
        self.ms += ms;
        if self.goes && self.ms >= SINKS {
            *self = Self::default();
            return true;
        }
        let later = |before: f64| before + seconds * 1000.0;
        self.shaken = self.shaken.map(later).filter(|ms| *ms < 240.0);
        self.learnt = self.learnt.map(|(cost, before)| (cost, before + ms)).filter(|(_, ms)| *ms < CLIMBS);
        let stands = !self.goes && self.covers();
        let back = Column {
            sign: Some(sprite(Sheet::SignsBig, "back")),
            ..Column::new(sprite(Sheet::Tiles, "plain"), zones.big)
        };
        let back = (back, column::up(zones.big, zones.bottom));
        let learn = self.column(game, zones, skill).filter(|_| stands);
        let moves = self.back.step(stands.then_some(back), ms, 0.0)
            | self.learn.step(learn, ms, motion::RISE_NEXT)
            | (self.shaken.is_some() || self.learnt.is_some() || !stands);
        if self.shown.as_ref().is_none_or(|(of, _)| *of != skill) {
            self.shown = Some((skill, Shown::skill(skill)));
        }
        let place = scene_place(&Plan::new(zones), zones);
        let shown = self.shown.as_mut().is_some_and(|(_, shown)| shown.step(seconds, place, still));
        let fresh = shown || moves || self.moves;
        self.moves = moves;
        fresh
    }

    /// Seconds until there is something new. None: it stands still.
    pub fn next(&self) -> Option<f64> {
        let shown = || self.shown.as_ref().and_then(|(_, shown)| shown.next());
        self.hand.and_then(|_| if self.moves { Some(1.0 / 60.0) } else { shown() })
    }

    /// The column at the right with its height: the skill itself, its price and the word. Not for one that is learnt.
    fn column(&self, game: &Match, zones: &Zones, skill: Skill) -> Option<(Column, i32)> {
        let state = state(game, skill);
        let opens = match (state, self.learnt) {
            (State::Learnt, None) => return None,
            (State::Learnt, _) => true,
            _ => state == State::Open,
        };
        let cost = self.learnt.map_or_else(|| price(game, skill), |(cost, _)| cost);
        let height = if opens { column::up } else { column::down }(zones.big, zones.bottom);
        let column = Column {
            state: if opens { Look::Ready } else { Look::Dark },
            ring: opens,
            light: if opens { height } else { 0 },
            tag: Some(Tag {
                price: vec![Piece::sign(sprite(Sheet::Signs, "ore")), Piece::text(cost.to_string())],
                change: vec![Piece::small("Learn")],
            }),
            ..top(state, skill, zones.big)
        };
        Some((column, height))
    }

    fn spot(&self, game: &Match, zones: &Zones, (x, y): (i32, i32)) -> Option<Spot> {
        let on = |[left, top, width, height]: column::Place| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        let plan = Plan::new(zones);
        let tile = Skill::ALL.into_iter().find(|skill| on(plan.place(*skill))).map(Spot::Tile);
        tile.or_else(|| {
            self.columns(game, zones).into_iter().find(|(_, place)| on(*place)).map(|(spot, _)| spot)
        })
    }

    /// The columns that can be tapped, and where.
    fn columns(&self, game: &Match, zones: &Zones) -> Vec<(Spot, column::Place)> {
        let floor = zones.floor();
        let back = column::place(&floor, Plan::new(zones).back, column::up(zones.big, zones.bottom));
        let learn = self.hand.filter(|skill| state(game, *skill) != State::Learnt);
        let learn = learn
            .and_then(|skill| self.column(game, zones, skill))
            .map(|(_, height)| (Spot::Learn, column::place(&floor, zones.width - column::WIDTH, height)));
        [(Spot::Back, back)].into_iter().chain(learn).collect()
    }

    /// Nothing goes past it: the planet is away.
    pub fn touch(&mut self, game: &Match, zones: &Zones, input: Input) -> Touched {
        match input {
            Input::Press { id, x, y } if self.held.is_none() => {
                self.over = None;
                let Some(spot) = self.spot(game, zones, zones.pixel(x, y)) else { return Touched::Held };
                self.held = Some((id, spot, true));
                self.moves = true;
                if let Spot::Tile(skill) = spot { self.take(skill) } else { Touched::Held }
            }
            Input::Move { id, x, y } => {
                let under = self.spot(game, zones, zones.pixel(x, y));
                if let Some((_, spot, on)) = self.held.as_mut().filter(|(finger, ..)| *finger == id) {
                    *on = under == Some(*spot);
                    self.moves = true;
                }
                Touched::Held
            }
            Input::Release { id, x, y } => {
                let under = self.spot(game, zones, zones.pixel(x, y));
                let held = self.held.take_if(|(finger, ..)| *finger == id);
                self.moves |= held.is_some();
                match held.map(|(_, spot, _)| spot).filter(|spot| Some(*spot) == under) {
                    Some(Spot::Back) => Touched::Back,
                    Some(Spot::Learn) => self.learn(game),
                    _ => Touched::Held,
                }
            }
            Input::Cancel { id } => {
                self.moves |= self.held.take_if(|(finger, ..)| *finger == id).is_some();
                Touched::Held
            }
            Input::Hover { x, y } => {
                let over = self.spot(game, zones, zones.pixel(x, y));
                self.moves |= over != self.over;
                self.over = over;
                Touched::Held
            }
            _ => Touched::Held,
        }
    }

    fn take(&mut self, skill: Skill) -> Touched {
        if self.hand == Some(skill) {
            return Touched::Held;
        }
        (self.hand, self.learnt, self.shaken) = (Some(skill), None, None);
        Touched::Chose
    }

    /// Learns the one in hand.
    pub fn learn(&mut self, game: &Match) -> Touched {
        let (Some(skill), Some((base, _))) = (self.hand, payer(game)) else { return Touched::Held };
        match state(game, skill) {
            State::Learnt => Touched::Held,
            State::Open => {
                self.learnt = Some((price(game, skill), 0.0));
                Touched::Learn(Command::Learn(base, skill))
            }
            _ => {
                self.shaken = Some(0.0);
                Touched::Refused
            }
        }
    }

    /// The next one comes into hand, after the last the first.
    pub fn next_skill(&mut self) -> Touched {
        let place = self.hand.map_or(0, |skill| skill as usize + 1);
        self.take(Skill::ALL[place % Skill::ALL.len()])
    }

    /// An arrow: the tile beside, above or below the one in hand.
    pub fn go(&mut self, key: Key) -> Touched {
        let Some(hand) = self.hand else { return Touched::Held };
        let (chain, tier) = (hand as usize / CHAIN, hand as usize % CHAIN);
        let (chain, tier) = match key {
            Key::Left => (chain.checked_sub(1), Some(tier)),
            Key::Right => (Some(chain + 1), Some(tier)),
            Key::Up => (Some(chain), Some(tier + 1).filter(|tier| *tier < CHAIN)),
            _ => (Some(chain), tier.checked_sub(1)),
        };
        // The last chain is shorter: from the side its highest tile is the nearest.
        let last = Skill::ALL.len() - 1;
        let to = chain.zip(tier).map(|(chain, tier)| (chain, chain * CHAIN + tier));
        let to = to.filter(|(chain, to)| chain * CHAIN <= last && (*to <= last || key == Key::Right));
        to.map_or(Touched::Held, |(_, to)| self.take(Skill::ALL[to.min(last)]))
    }

    /// Presses a part by its number among the controls.
    pub fn press(&mut self, game: &Match, control: usize) -> Touched {
        match Skill::ALL.get(control) {
            Some(skill) => self.take(*skill),
            None if control == Skill::ALL.len() => Touched::Back,
            None if control == Skill::ALL.len() + 1 => self.learn(game),
            None => Touched::Past,
        }
    }

    pub fn controls(&self, game: &Match, zones: &Zones) -> Vec<Control> {
        let plan = Plan::new(zones);
        let tile = |skill| Control { name: said(game, skill), place: plan.place(skill), on: true };
        let opens = self.hand.is_some_and(|skill| state(game, skill) == State::Open);
        let column = |(spot, place)| match spot {
            Spot::Learn => Control { name: "Learn".into(), place, on: opens },
            _ => Control { name: "Back".into(), place, on: true },
        };
        let columns = self.columns(game, zones).into_iter().map(column);
        Skill::ALL.into_iter().map(tile).chain(columns).collect()
    }

    /// The one in hand, in words, and what stands on the plate.
    pub fn said(&self, game: &Match) -> String {
        let words = |skill| {
            let why = why(game, skill).map_or(String::new(), |why| format!(" {why}"));
            format!("{}. {}{why}", said(game, skill), about(skill).line)
        };
        self.hand.map_or(String::new(), words)
    }

    pub fn draw(&self, picture: &mut Picture, game: &Match, zones: &Zones) {
        let Some(hand) = self.hand.filter(|_| self.covers()) else { return };
        let plan = Plan::new(zones);
        picture.tones.fill(Tone::Glacier);
        draw_head(picture, game, zones);
        for chain in Skill::ALL.chunks(CHAIN) {
            self.draw_chain(picture, game, &plan, chain);
        }
        draw_plate(picture, game, zones, &plan, hand);
        if let Some((_, shown)) = &self.shown {
            shown.draw(picture);
        }
        let touch = |spot| match self.held {
            Some((_, held, true)) if held == spot => column::PRESSED,
            None if self.over == Some(spot) => column::OVER,
            _ => 0,
        };
        self.back.draw(picture, plan.back, touch(Spot::Back));
        let x = zones.width - column::WIDTH + self.shaken.map_or(0, motion::shake);
        self.learn.draw(picture, x, touch(Spot::Learn));
    }

    /// The pipe with its light, then the tiles from the last to the first, each with its name.
    fn draw_chain(&self, picture: &mut Picture, game: &Match, plan: &Plan, chain: &[Skill]) {
        let (Some(&first), Some(&last)) = (chain.first(), chain.last()) else { return };
        let ((x, low), (_, high)) = (plan.tile(first), plan.tile(last));
        picture.fill(x - 7, high, 9, low - high, Tone::Night);
        picture.fill(x + 2, high, 6, low - high, Tone::Shade);
        if let Some(&skill) = chain.iter().rev().find(|skill| has(game, **skill)) {
            let front = plan.tile(skill).1;
            let climbs = self.learnt.filter(|_| self.hand == Some(skill));
            let light = front - climbs.map_or(plan.tier, |(_, ms)| motion::climb(ms, plan.tier));
            picture.fill(x - 1, light.max(high), 2, low - light.max(high), Tone::side(PLAYER as u8));
        }
        for &skill in chain.iter().rev() {
            let ((x, front), state) = (plan.tile(skill), state(game, skill));
            let ring = self.hand == Some(skill);
            Column { ring, ..top(state, skill, true) }.top(picture, x - column::WIDTH / 2, front);
            let (ground, ink, line) = match state {
                State::Learnt => (Tone::Night, Tone::Snow, Tone::Night),
                State::Open => (Tone::Snow, Tone::Night, Tone::Night),
                _ => (Tone::Glacier, Tone::Shade, Tone::Shade),
            };
            let name = about(skill).name;
            let wide = text::width(name, false) + 8;
            framed(picture, [x - wide / 2, front + NAME, wide, 15], ground, line);
            text::centred(picture, name, x, front + NAME + 3, false, ink);
            // A stone for each rival that has it, on the right end of the name.
            let sides = rivals(game, skill);
            let left = x - wide / 2 + wide - 8 * sides.len() as i32;
            for (place, side) in sides.into_iter().enumerate() {
                bar::stone(picture, [left + place as i32 * 8, front + NAME - 8, 7, 9], Some(side as u8));
            }
        }
    }
}

/// Its thing on a tile, or the question mark on a bare one.
fn top(state: State, skill: Skill, big: bool) -> Column {
    let missing = state == State::Missing;
    let stands = if missing { sprite(Sheet::Tiles, "plain") } else { about(skill).stands };
    Column {
        sign: missing.then(|| sprite(Sheet::SignsBig, "guide")),
        state: if state.is_lit() { Look::Ready } else { Look::Dark },
        ..Column::new(stands, big)
    }
}

/// The ore of the base that pays, and the head.
fn draw_head(picture: &mut Picture, game: &Match, zones: &Zones) {
    let y = if zones.upright { zones.top + 4 } else { 7 };
    let mut right = 10;
    if let Some((base, now)) = payer(game) {
        let next = game.answers().forecast.state.stores.get(&base).map_or(0, |store| store.ore) - now;
        let ore = Stock { sign: zones.sign("ore"), broken: None, now, next };
        let [x, _, width, _] = store(picture, right, y, zones.big, &[ore]);
        right = x + width;
    }
    let (x, y) =
        if zones.upright { (zones.width - 10 - text::width("Skills", true), y + 2) } else { (right + 9, y) };
    text::line(picture, "Skills", x, y, true, Tone::Night);
}

/// Where the small scene plays: at the left of the plate, lying above the words.
fn scene_place(plan: &Plan, zones: &Zones) -> column::Place {
    let [x, y, width, height] = plan.plate;
    match () {
        () if zones.low() => [x + 1, y + 1, 72, height - 2],
        () if zones.upright => [x + 1, y + 1, 112, height - 2],
        () => [x + 1, y + 1, width - 2, height - 80],
    }
}

/// The plate of the one in hand: its name, what it does, and why it cannot be learnt now.
fn draw_plate(picture: &mut Picture, game: &Match, zones: &Zones, plan: &Plan, skill: Skill) {
    let [x, y, width, _] = plan.plate;
    let [left, top, wide, high] = scene_place(plan, zones);
    plate(picture, plan.plate);
    let (at, mut row) = if zones.upright {
        picture.fill(left + wide, top, 1, high, Tone::Night);
        (left + wide + 8, y + 9)
    } else {
        picture.fill(left, top + high, wide, 1, Tone::Night);
        (x + 8, top + high + 7)
    };
    let (about, room) = (about(skill), x + width - 8 - at);
    text::line(picture, about.name, at, row, true, Tone::Night);
    row += 25;
    row += text::words(picture, about.line, at, row, room, Tone::Night) * text::line_height(false);
    let learnt = has(game, skill).then(|| "Learnt.".to_owned());
    if let Some(why) = learnt.or_else(|| why(game, skill)) {
        text::words(picture, &why, at, row, room, Tone::Shade);
    }
}

fn rivals(game: &Match, skill: Skill) -> Vec<Side> {
    let state = game.state();
    let learnt = |side: &Side| *side != PLAYER && state.learnt[*side as usize].contains(&skill);
    state.sides.iter().copied().filter(learnt).collect()
}

/// A skill in words: "Guard, 11 ore, can be learnt, blue has it".
fn said(game: &Match, skill: Skill) -> String {
    let state = state(game, skill);
    let what = match state {
        State::Learnt => "learnt",
        State::Open => "can be learnt",
        State::Dear(_) => "too dear",
        State::Closed(_) => "needs the skill before",
        State::Missing => "not found",
    };
    let mut words = vec![about(skill).name.to_owned()];
    if state != State::Learnt {
        words.push(format!("{} ore", price(game, skill)));
    }
    words.push(what.into());
    words.extend(
        rivals(game, skill).into_iter().map(|side| format!("{} has it", crate::controls::name(side))),
    );
    words.join(", ")
}

const ALL: &str = "skills rank2 guard rank3 panels crossing again drill harvest deep tower high";

/// The land of the pictures, with skills. `more`: what was found and learnt. `hand`: the skill in it.
fn scene(ore: i32, more: &str, hand: Option<Skill>) -> Box<Play> {
    let mut play = hand::scene(&format!("{RED}\npanels 41\n{more}"), ore, false, Hand::default());
    play.tree = Tree::with(hand);
    play
}

pub(crate) const SCENES: &[Scene] = &[
    ("skills-column", || scene(5, ALL, None)),
    ("skills-column-low", || scene(2, ALL, None)),
    ("skills", || {
        let found = "skills red rank2 guard panels drill harvest tower\nlearnt red rank2 panels";
        scene(11, found, Some(Skill::Guard))
    }),
    ("skills-first", || scene(5, "skills red panels", Some(Skill::Rank2))),
    ("skills-all", || {
        let yellow = "sides red yellow blue\nyellow 2 3\nbase 2\nyellow rank1 3";
        let learnt = "learnt red rank2 guard rank3 panels crossing drill harvest deep tower\n\
            learnt yellow rank2 panels\nlearnt blue rank2 guard drill harvest";
        scene(23, &format!("{yellow}\n{ALL}\n{learnt}"), Some(Skill::Again))
    }),
    ("skills-dear", || scene(7, &format!("{ALL}\nlearnt red drill"), Some(Skill::Harvest))),
];

#[cfg(test)]
mod tests {
    use rules::{Level, apply, campaign};

    use super::*;
    use crate::play::table::{PHONE, Table};
    use crate::{Key, Screen};

    /// The scene on the screen of a phone.
    fn table(ore: i32, more: &str) -> Table {
        let mut table = Table::new(1);
        table.play = *scene(ore, &format!("{ALL}\n{more}"), None);
        table.wait();
        table
    }

    impl Table {
        /// Taps a tile of the tree and gives what is said of it.
        fn skill(&mut self, name: &str) -> String {
            let controls = self.play.tree.controls(self.game(), &Zones::new(&self.shared.screen));
            let tile = controls.iter().find(|control| control.name.starts_with(name)).expect("it is there");
            let [x, y, width, height] = tile.place;
            self.tap(x + width / 2, y + height / 2);
            self.play.tree.said(self.game())
        }

        fn key(&mut self, key: Key) {
            crate::place::Place::input(&mut self.play, &mut self.shared, Input::Key(key));
            self.wait();
        }
    }

    #[test]
    fn no_level_of_the_campaign_has_skills() {
        for level in 1..=17 {
            let mut table = Table::new(level);
            assert!(table.control("Skills").is_none(), "level {level}");
            table.play.tree.open(&Match::start(&table.shared.levels[level - 1]));
            assert!(!table.play.tree.is_there(), "level {level}");
        }
    }

    /// The first planet with skills: they stand in a list of his own there.
    #[test]
    fn a_planet_of_the_map_has_the_way_in() {
        const HEARD: &str = "heard start32 claim ore rival warn energy dark base skill\n";
        let mut table = Table::on(PHONE, Some(HEARD), Play::start(32, false));
        table.column("Skills");
        assert!(table.play.tree.said(table.game()).starts_with("Panels, 4 ore, can be learnt."));
        let missing = "Rank 3, 12 ore, not found. It takes everything, and eats 1 ore a turn. Found on planet Causeway.";
        assert_eq!(table.skill("Rank 3"), missing);
    }

    #[test]
    fn learn_learns_and_undo_takes_it_back() {
        let mut table = table(5, "");
        let before = table.game().state().clone();
        let learn = Command::Learn(40, Skill::Drill);
        table.column("Skills");
        assert_eq!(table.play.tree.in_hand(), Some(Skill::Rank2));
        table.skill("Drill");
        table.skill("Drill");
        assert_eq!(table.game().kept(), []);
        table.column("Learn");
        assert_eq!(table.game().kept(), [learn]);
        assert_eq!(*table.game().state(), apply(&before, learn).unwrap().0);
        assert!(table.skill("Drill").starts_with("Drill, learnt."));
        for gone in ["Learn", "Undo", "End turn", "Pause"] {
            assert!(table.control(gone).is_none(), "{gone}");
        }
        table.column("Back");
        let drills = |table: &Table| table.game().answers().realms[0].prices.iter().any(|p| p.1 == 3);
        assert!(drills(&table));
        table.column("Undo");
        assert_eq!(*table.game().state(), before);
        assert!(!drills(&table) && table.control("Skills").is_some());
    }

    #[test]
    fn what_cannot_be_learnt_says_why() {
        let mut table = table(7, "learnt red drill");
        table.column("Skills");
        for (name, why) in [
            ("Harvest, 9 ore, too dear", "Costs 9 ore, you have 7."),
            ("Deep drill, 13 ore, needs the skill before", "Learn Harvest first."),
        ] {
            let said = table.skill(name);
            assert!(said.starts_with(name) && said.ends_with(why), "{said}");
            assert_eq!(table.play.tree.learn(table.shared.save.playing.as_ref().unwrap()), Touched::Refused);
        }
        assert_eq!(table.game().kept(), []);
    }

    #[test]
    fn arrows_go_through_the_tree_enter_learns_and_escape_goes_back() {
        let mut table = table(5, "");
        table.column("Skills");
        for (key, to) in [
            (Key::Left, Skill::Rank2),
            (Key::Up, Skill::Guard),
            (Key::Up, Skill::Rank3),
            (Key::Up, Skill::Rank3),
            (Key::Right, Skill::Again),
            (Key::Right, Skill::Deep),
            (Key::Right, Skill::High),
            (Key::Right, Skill::High),
            (Key::Up, Skill::High),
            (Key::Next, Skill::Rank2),
            (Key::Right, Skill::Panels),
            (Key::Down, Skill::Panels),
        ] {
            table.key(key);
            assert_eq!(table.play.tree.in_hand(), Some(to), "{key:?}");
        }
        table.key(Key::Accept);
        assert_eq!(table.game().kept(), [Command::Learn(40, Skill::Panels)]);
        table.key(Key::Back);
        assert!(!table.play.tree.is_there() && !table.play.pause.is_open());
        assert!(table.control("End turn").is_some());
    }

    #[test]
    fn end_does_not_wait_for_a_skill() {
        let mut table = Table::new(1);
        let red = "red 6 38-42 63\nred rank1 6! 38! 39! 42!\nskills rank2 panels drill";
        table.play = *hand::scene(red, 4, false, Hand::default());
        table.wait();
        assert!(table.control("Skills").is_some());
        let zones = Zones::new(&table.shared.screen);
        let up = column::up(zones.big, zones.bottom);
        let end = column::place(&zones.floor(), zones.width - column::WIDTH, up);
        assert_eq!(table.control("End turn"), Some(end));
    }

    #[test]
    fn every_movement_has_an_end() {
        let game = table(5, "").shared.save.playing.unwrap();
        let (mut tree, zones) = (Tree::default(), Zones::new(&PHONE));
        let ends = |tree: &mut Tree| {
            assert!((0..60).any(|_| {
                tree.step(&game, &zones, 1.0 / 60.0, false);
                !tree.moves
            }));
        };
        tree.open(&game);
        ends(&mut tree);
        assert!(matches!(tree.learn(&game), Touched::Learn(_)));
        ends(&mut tree);
        tree.close();
        ends(&mut tree);
        assert!(!tree.is_there());
    }

    /// Phones, tablets and windows: nothing lies on something else, and the longest words fit on the plate.
    #[test]
    fn all_stands_apart_on_every_screen() {
        let screens = [
            (780, 1688, 2.0, 47.0, 34.0),
            (1170, 2532, 3.0, 47.0, 34.0),
            (640, 1136, 2.0, 20.0, 0.0),
            (1640, 2360, 2.0, 24.0, 20.0),
            (1170, 1490, 2.0, 0.0, 0.0),
            (2360, 1640, 2.0, 24.0, 20.0),
            (2532, 1170, 3.0, 0.0, 21.0),
            (1440, 900, 1.0, 0.0, 0.0),
            (1920, 1080, 1.0, 0.0, 0.0),
        ];
        let game = |more: &str| {
            let first = hand::land(&format!("{RED}\n{more}\nstore 40 0 0"));
            Match::start(&Level { first, ..campaign().swap_remove(10) })
        };
        let (poor, new) = (game(ALL), game("skills red panels"));
        for (width, height, density, above, below) in screens {
            let zones = Zones::new(&Screen { width, height, density, covered: [above, 0.0, below, 0.0] });
            let (plan, wide) = (Plan::new(&zones), zones.width);
            let [x, y, plate, high] = plan.plate;
            let ice = zones.height - column::up(zones.big, zones.bottom) - 36;
            let ((_, low), (_, top)) = (plan.tile(Skill::Rank2), plan.tile(Skill::Deep));
            let names = |skill: Skill| {
                let (middle, half) = (plan.tile(skill).0, text::width(about(skill).name, false) / 2 + 4);
                (middle - half, middle + half)
            };
            let case = format!("{wide} x {} {:?}, {low} {top}", zones.height, plan.plate);
            assert!(
                names(Skill::Rank2).0 >= 0 && names(Skill::High).1 <= if zones.upright { wide } else { x },
                "{case}"
            );
            assert!(names(Skill::Harvest).1 <= names(Skill::High).0, "{case}");
            assert!(top - 51 >= zones.top, "{case}");
            assert!(y >= if zones.upright { low + 21 } else { 0 } && y + high < ice, "{case}");
            assert!(low + 21 <= zones.height - zones.bottom && x + plate <= wide, "{case}");
            let [_, _, scene, tall] = scene_place(&plan, &zones);
            let (room, rest) =
                if zones.upright { (plate - scene - 18, high - 34) } else { (plate - 16, high - tall - 34) };
            for (game, skill) in
                [&poor, &new].into_iter().flat_map(|game| Skill::ALL.map(|skill| (game, skill)))
            {
                let why = why(game, skill).map_or(0, |why| text::rows(&why, room));
                let rows = text::rows(about(skill).line, room) + why;
                assert!(
                    tall > 40 && rows * text::line_height(false) <= rest,
                    "{case}: {skill} {rows} {rest}"
                );
            }
        }
    }
}
