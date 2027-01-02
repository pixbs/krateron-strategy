//! The skills: a constellation of four chains, and a plate that shows what the one in hand does. It covers the planet.

use kit::column;
use kit::key::{ALONE, Form, Key as Cap, SECOND, State as Next, Touch};
use kit::plate::{self, Told};
use kit::sprite::{Paint, Sheet};
use kit::{Picture, Tone, bar, motion, shape, text};
use rules::{Command, Side, Skill, TileId, learnable, planets, skill_price};

use super::Play;
use super::hand::{self, Hand, RED};
use super::hud::{Zones, sprite};
use crate::match_::{Match, PLAYER, colour};
use crate::place::{Main, Row, places};
use crate::scenes::Scene;
use crate::shown::Shown;
use crate::space::{Camera, draw_stars};
use crate::story;
use crate::words::{self, Named, named, word};
use crate::{Control, Input, Key, controls};

/// Milliseconds until light has climbed to what was learnt.
const CLIMBS: f64 = 500.0;
/// So long Learn takes no tap: a moment ago End turn stood there.
const WAITS: f64 = 300.0;
/// From the middle of a hexagon to its corner, and so much more for the one in hand.
const RADIUS: i32 = 17;
const LARGER: i32 = 4;
/// From the middle of a hexagon to its name, and to the end of the name.
const NAME: i32 = 24;
const END: i32 = NAME + 11;
/// So far a skill stands beside the middle of its chain, from the first one up.
const ASIDE: [i32; 3] = [0, 3, -3];
/// From the edge of the plate to the small scene.
const FRAME: i32 = 5;
/// Capitals and figures.
const LETTERS: i32 = 9;
const LETTERS_BIG: i32 = 18;

/// The base that pays, and its ore: the richest one.
pub(crate) fn payer(game: &Match) -> Option<(TileId, i32)> {
    let bases = game.answers().realms.iter().filter_map(|holding| holding.realm.base);
    bases.map(|base| (base, game.state().stores.get(&base).map_or(0, |store| store.ore))).max_by_key(|b| b.1)
}

/// What was found and can be learnt here.
pub(crate) fn found(game: &Match) -> &[Skill] {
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
        Skill::Rank2 => "key-rank-2",
        Skill::Rank3 => "key-rank-3",
        Skill::Panels => "panels",
        Skill::Crossing => "crossing",
        Skill::Again => "twice",
        Skill::Drill => "drill",
        Skill::Harvest => "harvest",
        Skill::Deep => "deep",
        Skill::Tower => "tower",
        Skill::High => "high-tower",
        Skill::Gate => "gate",
        Skill::Walk => "walk",
        Skill::Ram => "ram",
        Skill::Landing => "landing",
        Skill::Bright => "bright",
        Skill::Ember => "ember",
        Skill::Gardener => "gardener",
        Skill::Salvage => "salvage",
        Skill::Barter => "barter",
        Skill::Callup => "callup",
    }
}

/// Its name.
pub(crate) fn name(skill: Skill) -> Named {
    match skill {
        Skill::Rank2 => named!("skill.rank-2"),
        Skill::Rank3 => named!("skill.rank-3"),
        Skill::Panels => named!("skill.panels"),
        Skill::Crossing => named!("skill.crossing"),
        Skill::Again => named!("skill.again"),
        Skill::Drill => named!("skill.drill"),
        Skill::Harvest => named!("skill.harvest"),
        Skill::Deep => named!("skill.deep-drill"),
        Skill::Tower => named!("skill.tower"),
        Skill::High => named!("skill.high-tower"),
        Skill::Gate => named!("skill.gate"),
        Skill::Walk => named!("skill.long-walk"),
        Skill::Ram => named!("skill.ram"),
        Skill::Landing => named!("skill.landing"),
        Skill::Bright => named!("skill.bright-panels"),
        Skill::Ember => named!("skill.ember"),
        Skill::Gardener => named!("skill.gardener"),
        Skill::Salvage => named!("skill.salvage"),
        Skill::Barter => named!("skill.barter"),
        Skill::Callup => named!("skill.call-up"),
    }
}

/// What it does.
pub(crate) fn line(skill: Skill) -> &'static str {
    match skill {
        Skill::Rank2 => word!("skill-text.rank-2"),
        Skill::Rank3 => word!("skill-text.rank-3"),
        Skill::Panels => word!("skill-text.panels"),
        Skill::Crossing => word!("skill-text.crossing"),
        Skill::Again => word!("skill-text.again"),
        Skill::Drill => word!("skill-text.drill"),
        Skill::Harvest => word!("skill-text.harvest"),
        Skill::Deep => word!("skill-text.deep-drill"),
        Skill::Tower => word!("skill-text.tower"),
        Skill::High => word!("skill-text.high-tower"),
        Skill::Gate => word!("skill-text.gate"),
        Skill::Walk => word!("skill-text.long-walk"),
        Skill::Ram => word!("skill-text.ram"),
        Skill::Landing => word!("skill-text.landing"),
        Skill::Bright => word!("skill-text.bright-panels"),
        Skill::Ember => word!("skill-text.ember"),
        Skill::Gardener => word!("skill-text.gardener"),
        Skill::Salvage => word!("skill-text.salvage"),
        Skill::Barter => word!("skill-text.barter"),
        Skill::Callup => word!("skill-text.call-up"),
    }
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
        State::Dear(ore) => Some(word!("skill.you-have", ore = ore)),
        State::Closed(before) => Some(closed(before)),
        State::Missing => missing(skill),
    }
}

fn closed(before: Skill) -> String {
    word!("skill.learn-first", skill = name(before))
}

fn missing(skill: Skill) -> Option<String> {
    let word = skill.to_string();
    let gives = planets().iter().find(|planet| planet.gives.as_ref() == Some(&word))?;
    Some(word!("skill.win-planet", planet = story::planet(gives.id)))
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
    /// The left edge of the four chains, and from one to the next.
    left: i32,
    apart: i32,
    /// The middle of the first skills, and from one skill of a chain to the next.
    low: i32,
    tier: i32,
    /// From the middle of the lowest hexagons to the end of their names.
    end: i32,
    /// Left, top and width of the plate, and the edge it never reaches.
    plate: [i32; 3],
    floor: i32,
    /// Width and height of the scene. Upright it is as high as the plate.
    scene: [i32; 2],
    upright: bool,
    back: column::Place,
    learn: column::Place,
}

/// The left edge of the first chain, from one chain to the next, and the edge that names stay away from.
type Columns = [i32; 3];

fn middle(skill: Skill, [left, apart, _]: Columns) -> i32 {
    let (chain, tier) = skill.place();
    left + apart * (2 * chain as i32 + 1) / 2 + ASIDE[tier]
}

/// The name below its hexagon, in two rows where it comes too near to the one beside it or to an edge.
fn named(skill: Skill, columns: Columns) -> (&'static str, Option<&'static str>) {
    let [_, apart, edge] = columns;
    let wide = |skill| text::width(name(skill).text, false);
    let (chain, tier) = skill.place();
    let beside = |other: &Skill| other.place().1 == tier && other.place().0.abs_diff(chain) == 1;
    let mut beside = Skill::FIRST.into_iter().filter(beside);
    let near = beside.any(|other| (wide(skill) + wide(other) + 1) / 2 + 4 > apart);
    let x = middle(skill, columns);
    let near = near || wide(skill) / 2 + 2 > x.min(edge - x);
    text::whole(name(skill).text, if near { apart - 4 } else { i32::MAX })
}

impl Plan {
    fn new(zones: &Zones) -> Self {
        let Zones { width, height, upright, .. } = *zones;
        let main = places(zones, Main::Outside(2), Row::None, &Told::default()).main;
        let (back, learn) = (main[0], main[1]);
        let end = |columns: Columns| {
            let mut low = Skill::FIRST.into_iter().filter(|skill| skill.place().1 == 0);
            END + if low.any(|skill| named(skill, columns).1.is_some()) { SECOND } else { 0 }
        };
        if !upright {
            let (aside, lower) = ((width - 484).max(0) / 3, (height - 300).max(0) / 2);
            let left = 252 + aside;
            let end = end([12 + aside, 58, left]);
            let low = (height - 52 - lower).min(height - zones.bottom - end - 4);
            // Beside the keys, or above them where that is too narrow for words.
            let beside = learn[0] - 2 - left;
            let is_free = beside >= 110;
            let wide = if is_free { beside } else { width - 10 - left }.min(130);
            return Self {
                left: 12 + aside,
                apart: 58,
                low,
                tier: ((low - 30) / 2).min(82),
                end,
                plate: [left, 34 + lower, wide],
                floor: if is_free { height - 8.max(zones.bottom) } else { back[1] - 4 },
                scene: [wide - 2 * FRAME, 92],
                upright,
                back,
                learn,
            };
        }
        let upper = |scene: i32, floor: i32| {
            let mut plan = Self {
                left: 12,
                apart: (width - 24) / 4,
                low: 0,
                tier: 0,
                end: end([12, (width - 24) / 4, width]),
                plate: [12, 0, width - 24],
                floor,
                scene: [scene, 76],
                upright,
                back,
                learn,
            };
            // The tree never moves, whatever is learnt: the plate has room for the longest words.
            let most = |skill: Skill| {
                let ends = [skill.before().map(closed), missing(skill)].into_iter().flatten();
                let ends = ends.map(|words| text::rows(&words, plan.room())).max().unwrap_or(0);
                plan.tall(text::rows(line(skill), plan.room()) + ends.max(2))
            };
            let most = Skill::FIRST.into_iter().map(most).max().unwrap_or(0);
            // What is left on a high screen stands half above and half below.
            let first = zones.top + RADIUS + LARGER + 1;
            let free = floor - most - plan.end - 5 - first;
            plan.tier = (free / 2).min(72);
            let rest = (free - 2 * plan.tier).max(0);
            plan.low = first + 2 * plan.tier + rest / 2;
            plan.plate[1] = plan.low + plan.end + 5 + (rest / 4).min(6);
            plan
        };
        let first = upper(if zones.low() { 68 } else { 96 }, learn[1] - 4);
        // Where long words leave the names too little room the scene is smaller, and then there is none.
        let fits = |plan: &Self| {
            let [below, step] = plan.rows();
            let long = Skill::FIRST.into_iter().any(|skill| named(skill, plan.columns()).1.is_some());
            plan.tier >= LETTERS + RADIUS + if long { below + step } else { NAME }
        };
        let less = [44, 0].into_iter().map(|scene| upper(scene, learn[1]));
        [first].into_iter().chain(less).find(fits).unwrap_or_else(|| upper(0, learn[1]))
    }

    /// The middle of a hexagon.
    fn spot(&self, skill: Skill) -> [i32; 2] {
        let (_, tier) = skill.place();
        [middle(skill, self.columns()), self.low - tier as i32 * self.tier]
    }

    /// Upright names go nearly up to the edge of the screen, lying up to the plate.
    fn columns(&self) -> Columns {
        let [left, _, wide] = self.plate;
        [self.left, self.apart, if self.upright { left + wide + 10 } else { left }]
    }

    /// From the middle of a hexagon to a name of two rows, and from one row to the next. Closer on a low screen.
    fn rows(&self) -> [i32; 2] {
        if self.tier < NAME + SECOND + LETTERS + RADIUS { [NAME - 5, SECOND - 1] } else { [NAME, SECOND] }
    }

    /// Where a finger hits a skill: with its name, as wide as the chain.
    fn place(&self, skill: Skill) -> column::Place {
        let [x, y] = self.spot(skill);
        [x - self.apart / 2 + 2, y - RADIUS - 3, self.apart - 4, (RADIUS + 3 + self.end).min(self.tier)]
    }

    /// How wide the words on the plate can be.
    fn room(&self) -> i32 {
        let beside = if self.upright { self.scene[0] + FRAME } else { 0 };
        self.plate[2] - beside - 2 * plate::FREE
    }

    /// How high the plate of a skill is.
    fn high(&self, game: &Match, skill: Skill) -> i32 {
        let row = |words: &str| text::rows(words, self.room());
        let rows = row(line(skill))
            + ending(game, skill).map_or(0, |words| row(&words))
            + i32::from(has_price(game, skill));
        self.tall(rows)
    }

    /// The same with so many rows below the name.
    fn tall(&self, rows: i32) -> i32 {
        let words = LETTERS + rows * text::line_height(false) + 2 * plate::FREE;
        let [_, scene] = self.scene;
        if self.upright { words.max(scene + 2 * FRAME) } else { words + scene + FRAME }
    }

    /// The plate of a skill, and the scene that plays in it.
    fn plate(&self, game: &Match, skill: Skill) -> [column::Place; 2] {
        let ([x, y, wide], high, [scene, tall]) = (self.plate, self.high(game, skill), self.scene);
        let y = y.min(self.floor - high);
        let tall = if self.upright { high - 2 * FRAME } else { tall };
        [[x, y, wide, high], [x + FRAME, y + FRAME, scene, tall]]
    }
}

/// The tree as it moves, and the finger on it. The default is not on the screen.
#[derive(Default)]
pub(crate) struct Tree {
    /// The skill in hand, as long as there is a tree.
    hand: Option<Skill>,
    /// Milliseconds since it was called.
    ms: f64,
    /// The finger that is down, what it touched, and whether it is still there.
    held: Option<(u32, Spot, bool)>,
    /// What is under the mouse.
    over: Option<Spot>,
    /// The one in hand was learnt just now: for so many milliseconds light climbs to it.
    learnt: Option<f64>,
    shaken: Option<f64>,
    /// Back, and whether Learn is there.
    flaps: motion::Flaps<bool>,
    /// Less motion: nothing beats.
    still: bool,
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
        Self { hand, ..Self::default() }
    }

    pub fn close(&mut self) {
        *self = Self::default();
    }

    /// It answers, and the screen is its own.
    pub fn is_open(&self) -> bool {
        self.hand.is_some()
    }

    /// Goes on by some seconds. True if there is something new to draw.
    pub fn step(&mut self, game: &Match, zones: &Zones, seconds: f64, still: bool) -> bool {
        let Some(skill) = self.hand else { return false };
        let ms = if still { f64::INFINITY } else { seconds * 1000.0 };
        self.ms += seconds * 1000.0;
        let later = |before: f64| before + seconds * 1000.0;
        self.shaken = self.shaken.map(later).filter(|ms| *ms < 240.0);
        self.learnt = self.learnt.map(|before| before + ms).filter(|ms| *ms < CLIMBS);
        self.still = still;
        self.flaps.turn(self.ms, still, [true, state(game, skill) == State::Open]);
        let moves = self.flaps.moves(self.ms) || self.shaken.is_some() || self.learnt.is_some();
        if self.shown.as_ref().is_none_or(|(of, _)| *of != skill) {
            self.shown = Some((skill, Shown::skill(skill)));
        }
        let [_, place] = Plan::new(zones).plate(game, skill);
        let shown = self
            .shown
            .as_mut()
            .filter(|_| place[2] > 0)
            .is_some_and(|(_, shown)| shown.step(seconds, place, still));
        let fresh = shown || moves || self.moves;
        self.moves = moves;
        fresh
    }

    /// Seconds until there is something new. None: it stands still.
    pub fn next(&self) -> Option<f64> {
        let shown = || self.shown.as_ref().and_then(|(_, shown)| shown.next());
        self.hand.and_then(|_| if self.moves { Some(1.0 / 60.0) } else { shown() })
    }

    fn spot(&self, game: &Match, zones: &Zones, (x, y): (i32, i32)) -> Option<Spot> {
        let on = |[left, top, width, height]: column::Place| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        let plan = Plan::new(zones);
        let tile = Skill::FIRST.into_iter().find(|skill| on(plan.place(*skill))).map(Spot::Tile);
        tile.or_else(|| {
            self.keys(game, &plan).into_iter().find(|(_, place)| on(*place)).map(|(spot, _)| spot)
        })
    }

    /// The keys that can be tapped, and where.
    fn keys(&self, game: &Match, plan: &Plan) -> Vec<(Spot, column::Place)> {
        let learn = self.hand.filter(|skill| state(game, *skill) == State::Open);
        let learn = learn.map(|_| (Spot::Learn, plan.learn));
        [(Spot::Back, plan.back)].into_iter().chain(learn).collect()
    }

    /// Nothing goes past it: the planet is away.
    pub fn touch(&mut self, game: &Match, zones: &Zones, input: Input) -> Touched {
        match input {
            Input::Press { id, x, y } if self.held.is_none() => {
                self.over = None;
                let Some(spot) = self.spot(game, zones, zones.pixel(x, y)) else { return Touched::Held };
                if spot == Spot::Learn && self.ms < WAITS {
                    return Touched::Held;
                }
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
                self.learnt = Some(0.0);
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
        self.take(Skill::FIRST[place % Skill::FIRST.len()])
    }

    /// An arrow: the skill beside, above or below the one in hand.
    pub fn go(&mut self, key: Key) -> Touched {
        let Some(hand) = self.hand else { return Touched::Held };
        let (chain, tier) = hand.place();
        let (chain, tier) = match key {
            Key::Left => (chain.checked_sub(1), Some(tier)),
            Key::Right => (Some(chain + 1), Some(tier)),
            Key::Up => (Some(chain), Some(tier + 1)),
            _ => (Some(chain), tier.checked_sub(1)),
        };
        let chain = chain.and_then(|chain| Skill::CHAINS.get(chain)).map(|chain| {
            let shown = chain.iter().filter(|skill| Skill::FIRST.contains(skill)).count();
            &chain[..shown]
        });
        // From the side the highest one of a shorter chain is the nearest.
        let to = chain.zip(tier).and_then(|(chain, tier)| match key {
            Key::Left | Key::Right => chain.get(tier.min(chain.len().checked_sub(1)?)),
            _ => chain.get(tier),
        });
        to.map_or(Touched::Held, |skill| self.take(*skill))
    }

    /// Presses a part by its number among the controls.
    pub fn press(&mut self, game: &Match, control: usize) -> Touched {
        match Skill::FIRST.get(control) {
            Some(skill) => self.take(*skill),
            None if control == Skill::FIRST.len() => Touched::Back,
            None if control == Skill::FIRST.len() + 1 => self.learn(game),
            None => Touched::Past,
        }
    }

    pub fn controls(&self, game: &Match, zones: &Zones) -> Vec<Control> {
        let plan = Plan::new(zones);
        let tile = |skill| Control { name: said(game, skill), place: plan.place(skill), on: true };
        let key = |(spot, place)| match spot {
            Spot::Learn => Control { name: word!("key.learn").into(), place, on: true },
            _ => Control { name: word!("key.back").into(), place, on: true },
        };
        let keys = self.keys(game, &plan).into_iter().map(key);
        Skill::FIRST.into_iter().map(tile).chain(keys).collect()
    }

    /// The one in hand, in words, and what stands on the plate.
    pub fn said(&self, game: &Match) -> String {
        let words = |skill| {
            let why = why(game, skill).unwrap_or_default();
            words::said(&[said(game, skill), words::sentences([line(skill), &why])])
        };
        self.hand.map_or(String::new(), words)
    }

    pub fn draw(&self, picture: &mut Picture, game: &Match, zones: &Zones) {
        let Some(hand) = self.hand else { return };
        let plan = Plan::new(zones);
        let ms = if self.still { 0.0 } else { self.ms };
        draw_stars(picture, &Camera { at: [0.0; 2], zoom: 1.0 }, ms / 1000.0);
        draw_head(picture, game, zones, &plan);
        for skill in Skill::FIRST {
            self.draw_way(picture, game, &plan, skill);
        }
        for skill in Skill::FIRST {
            self.draw_skill(picture, game, &plan, skill);
        }
        draw_plate(picture, game, &plan, hand);
        if let Some((_, shown)) = self.shown.as_ref().filter(|_| plan.scene[0] > 0) {
            shown.draw(picture);
        }
        let touch = |spot| match self.held {
            Some((_, held, true)) if held == spot => Touch::Pressed,
            None if self.over == Some(spot) => Touch::Over,
            _ => Touch::None,
        };
        let key =
            |spot, sign, word| Cap { sign, word, room: ALONE, touch: touch(spot), ms, ..Cap::default() };
        key(Spot::Back, "back", word!("key.back")).appear(picture, plan.back, self.flaps.ms(0, self.ms));
        if state(game, hand) == State::Open {
            let learn =
                Cap { form: Form::Star, state: Next::Next, ..key(Spot::Learn, "", word!("key.learn")) };
            learn.appear(picture, plan.learn, self.flaps.ms(1, self.ms));
        }
    }

    /// Dots from the skill before, and the light that has climbed to one that is learnt.
    fn draw_way(&self, picture: &mut Picture, game: &Match, plan: &Plan, skill: Skill) {
        let Some(before) = skill.before() else { return };
        let ([x, high], [from, low]) = (plan.spot(skill), plan.spot(before));
        let long = low - high;
        let at = |up: i32| from + (x - from) * up / long;
        for up in (0..long).step_by(3) {
            picture.set(at(up), low - up, Tone::Shade);
        }
        if has(game, skill) {
            let climbs = self.learnt.filter(|_| self.hand == Some(skill));
            for up in 0..climbs.map_or(long, |ms| (f64::from(long) * ms / CLIMBS) as i32) {
                picture.fill(at(up), low - up, 2, 1, Tone::Snow);
            }
        }
    }

    /// Its hexagon and its name.
    fn draw_skill(&self, picture: &mut Picture, game: &Match, plan: &Plan, skill: Skill) {
        let (chosen, state, [x, y]) = (self.hand == Some(skill), state(game, skill), plan.spot(skill));
        let (face, border, ink) = match state {
            State::Learnt => (Tone::Snow, Tone::Snow, Tone::Night),
            State::Open => (Tone::Shade, Tone::Glacier, Tone::Snow),
            State::Missing => (Tone::Night, Tone::Shade, Tone::Shade),
            _ => (Tone::Night, Tone::Shade, Tone::Glacier),
        };
        let (radius, border) = if chosen { (RADIUS + LARGER, Tone::Snow) } else { (RADIUS, border) };
        let shaken = self.shaken.filter(|_| chosen).map_or(0, motion::shake);
        shape::hexagon(picture, [x + shaken, y], radius, [face, border]);
        let sign = sprite(Sheet::SignsBig, if state == State::Missing { "guide" } else { drawing(skill) });
        let paint = Paint { ink: Some(ink), ..Paint::default() };
        sign.draw(picture, x + shaken - sign.width / 2, y - sign.height / 2, paint);

        let (first, second) = named(skill, plan.columns());
        let (names, [below, step]) = ([Some(first), second].into_iter().flatten(), plan.rows());
        let top = y + if second.is_some() { below } else { NAME };
        let wide = names.clone().map(|name| text::width(name, false)).max().unwrap_or(0);
        let high = LETTERS + if second.is_some() { step } else { 0 };
        // The way ends below the name.
        picture.fill(x - wide / 2 - 1, top - 2, wide + 2, high + 4, Tone::Night);
        for (row, name) in (0..).zip(names) {
            let tone = if chosen { Tone::Snow } else { Tone::Glacier };
            text::centred(picture, name, x, top + row * step, false, tone);
        }
        // A stone for each rival that has it, on the right end of the name.
        let sides = rivals(game, skill);
        let left = x + wide / 2 + 3 - 8 * sides.len() as i32;
        for (place, side) in sides.into_iter().enumerate() {
            bar::stone(picture, [left + place as i32 * 8, top - 10, 7, 9], Some(colour(game.state(), side)));
        }
    }
}

/// The ore of the base that pays, and the head.
fn draw_head(picture: &mut Picture, game: &Match, zones: &Zones, plan: &Plan) {
    let y = if zones.upright { zones.top + 6 } else { 8 };
    if let Some((base, now)) = payer(game) {
        let next = game.answers().forecast.state.stores.get(&base).map_or(0, |store| store.ore) - now;
        let sign = zones.sign("ore");
        sign.draw(picture, 10, y + (LETTERS_BIG - sign.height) / 2, Paint::default());
        let (words, y) = (now.to_string(), y + (LETTERS_BIG - LETTERS) / 2);
        let left = 10 + sign.width + 4;
        text::line(picture, &words, left, y, false, Tone::Snow);
        if next != 0 {
            let left = left + text::width(&words, false) + 2;
            text::line(picture, &column::signed(next), left, y, false, Tone::Glacier);
        }
    }
    let right = if zones.upright { zones.width - 12 } else { plan.plate[0] - 12 };
    let title = word!("skills.title");
    // On a low screen the highest hexagon stands beside it: a long one is written small.
    let [x, middle] = plan.spot(Skill::Deep);
    let beside = middle - RADIUS - LARGER < y + LETTERS_BIG;
    let big = !beside || right - text::width(title, true) > x + RADIUS;
    text::line(picture, title, right - text::width(title, big), y, big, Tone::Snow);
}

/// The plate of the one in hand: a scene, its name, what it does, its price, and why it cannot be learnt now.
fn draw_plate(picture: &mut Picture, game: &Match, plan: &Plan, skill: Skill) {
    let [place, [left, top, wide, high]] = plan.plate(game, skill);
    plate::bare(picture, place);
    let (x, mut y) = if plan.upright {
        (left + wide + plate::FREE, place[1] + plate::FREE)
    } else {
        (place[0] + plate::FREE, top + high + plate::FREE)
    };
    let row = text::line_height(false);
    text::line(picture, name(skill).text, x, y, false, Tone::Night);
    y += row + text::words(picture, line(skill), x, y + row, plan.room(), Tone::Shade) * row;
    if has_price(game, skill) {
        let price = price(game, skill).to_string();
        text::line(picture, &price, x, y, false, Tone::Night);
        let right = x + text::width(&price, false) + 3;
        sprite(Sheet::Signs, "ore").draw(picture, right, y - 2, Paint::default());
        y += row;
    }
    if let Some(words) = ending(game, skill) {
        text::words(picture, &words, x, y, plan.room(), Tone::Night);
    }
}

/// The plate says the price where ore is all that is asked for.
fn has_price(game: &Match, skill: Skill) -> bool {
    matches!(state(game, skill), State::Open | State::Dear(_))
}

/// The last words of the plate.
fn ending(game: &Match, skill: Skill) -> Option<String> {
    if has(game, skill) { Some(word!("skill.learnt").into()) } else { why(game, skill) }
}

fn rivals(game: &Match, skill: Skill) -> Vec<Side> {
    let state = game.state();
    let learnt = |side: &Side| *side != PLAYER && state.learnt[*side as usize].contains(&skill);
    state.sides.iter().copied().filter(learnt).collect()
}

/// A skill in words: "Drill, 11 ore, can be learnt, blue has it".
fn said(game: &Match, skill: Skill) -> String {
    let state = state(game, skill);
    let what = match state {
        State::Learnt => word!("said.learnt"),
        State::Open => word!("said.can-learn"),
        State::Dear(_) => word!("said.too-dear"),
        State::Closed(_) => word!("said.needs-before"),
        State::Missing => word!("said.not-found"),
    };
    let mut words = vec![name(skill).text.to_owned()];
    if state != State::Learnt {
        words.push(word!("said.costs", ore = price(game, skill)));
    }
    words.push(what.into());
    words.extend(
        rivals(game, skill)
            .into_iter()
            .map(|side| word!("said.has-it", side = controls::whose(game.state(), side))),
    );
    words::commas(&words)
}

const ALL: &str = "skills rank2 rank3 panels crossing again drill harvest deep tower high";

/// The land of the pictures, with skills. `more`: what was found and learnt. `hand`: the skill in it.
fn scene(ore: i32, more: &str, hand: Option<Skill>) -> Box<Play> {
    let mut play = hand::scene(&format!("{RED}\npanels 41\n{more}"), ore, false, Hand::default());
    play.tree = Tree::with(hand);
    play
}

pub(crate) const SCENES: &[Scene] = &[
    ("skills-key", || scene(5, ALL, None)),
    ("skills-key-low", || scene(2, ALL, None)),
    ("skills", || {
        let found = "skills red rank2 panels crossing drill harvest tower\nlearnt red rank2 panels";
        scene(11, found, Some(Skill::Crossing))
    }),
    ("skills-first", || scene(5, "skills red panels", Some(Skill::Rank2))),
    ("skills-all", || {
        let yellow = "sides red yellow blue\nyellow 2 3\nbase 2\nyellow rank1 3";
        let learnt = "learnt red rank2 rank3 panels crossing drill harvest deep tower\n\
            learnt yellow rank2 panels\nlearnt blue rank2 rank3 drill harvest";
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
        /// Taps a skill of the tree and gives what is said of it.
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
            assert!(!table.play.tree.is_open(), "level {level}");
        }
    }

    /// The first planet with skills: they stand in a list of his own there.
    #[test]
    fn a_planet_of_the_map_has_the_way_in() {
        const HEARD: &str = "heard start32 claim ore rival warn energy dark base skill\n";
        let mut table = Table::on(PHONE, Some(HEARD), Play::start(32, false));
        table.press("Skills");
        assert!(table.play.tree.said(table.game()).starts_with("Rank 2, 4 ore, can be learnt."));
        let missing = "Rank 3, 12 ore, not found. It takes everything, and eats 1 ore a turn. Win The last gate to get it.";
        assert_eq!(table.skill("Rank 3"), missing);
    }

    #[test]
    fn learn_learns_and_undo_takes_it_back() {
        let mut table = table(5, "");
        let before = table.game().state().clone();
        let learn = Command::Learn(40, Skill::Drill);
        table.press("Skills");
        assert_eq!(table.play.tree.hand, Some(Skill::Rank2));
        table.skill("Drill");
        table.skill("Drill");
        assert_eq!(table.game().kept(), []);
        table.press("Learn");
        assert_eq!(table.game().kept(), [learn]);
        assert_eq!(*table.game().state(), apply(&before, learn).unwrap().0);
        assert!(table.skill("Drill").starts_with("Drill, learnt."));
        for gone in ["Learn", "Undo", "End turn", "Pause"] {
            assert!(table.control(gone).is_none(), "{gone}");
        }
        table.press("Back");
        let drills = |table: &Table| table.game().answers().realms[0].prices.iter().any(|p| p.1 == 3);
        assert!(drills(&table));
        table.press("Undo");
        assert_eq!(*table.game().state(), before);
        assert!(!drills(&table) && table.control("Skills").is_some());
    }

    #[test]
    fn what_cannot_be_learnt_says_why() {
        let mut table = table(7, "learnt red drill");
        table.press("Skills");
        for (name, why) in [
            ("Harvest, 9 ore, too dear", "You have 7."),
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
        table.press("Skills");
        for (key, to) in [
            (Key::Left, Skill::Rank2),
            (Key::Up, Skill::Rank3),
            (Key::Up, Skill::Rank3),
            (Key::Right, Skill::Crossing),
            (Key::Up, Skill::Again),
            (Key::Up, Skill::Again),
            (Key::Right, Skill::Deep),
            (Key::Right, Skill::High),
            (Key::Right, Skill::High),
            (Key::Up, Skill::High),
            (Key::Next, Skill::Rank2),
            (Key::Right, Skill::Panels),
            (Key::Down, Skill::Panels),
        ] {
            table.key(key);
            assert_eq!(table.play.tree.hand, Some(to), "{key:?}");
        }
        table.key(Key::Accept);
        assert_eq!(table.game().kept(), [Command::Learn(40, Skill::Panels)]);
        table.key(Key::Back);
        assert!(!table.play.tree.is_open() && !table.play.pause.is_open());
        assert!(table.control("End turn").is_some());
    }

    #[test]
    fn end_does_not_wait_for_a_skill() {
        let mut table = Table::new(1);
        let red = "red 6 38-42 63\nred rank1 6! 38! 39! 42!\nskills rank2 panels drill";
        table.play = *hand::scene(red, 4, false, Hand::default());
        table.wait();
        assert!(table.control("Skills").is_some());
        assert!(table.play.hand.view(table.game()).is_done());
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
        assert!(!tree.is_open());
    }

    /// Phones, tablets and windows: nothing lies on something else, and the longest words fit on the plate.
    #[test]
    fn all_stands_apart_on_every_screen() {
        crate::words::in_each(|| {
            let screens = [
                (780, 1688, 2.0, 47.0, 34.0),
                (1170, 2532, 3.0, 47.0, 34.0),
                (640, 1136, 2.0, 20.0, 0.0),
                (1640, 2360, 2.0, 24.0, 20.0),
                (1170, 1490, 2.0, 0.0, 0.0),
                (520, 740, 2.0, 0.0, 0.0),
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
                for game in [&poor, &new] {
                    let plan = Plan::new(&zones);
                    let case = format!("{} x {}, tier {}", zones.width, zones.height, plan.tier);
                    let names = |skill: Skill| {
                        let (first, second) = named(skill, plan.columns());
                        let wide = |name| text::width(name, false);
                        let half = wide(first).max(second.map_or(0, wide)) / 2;
                        [plan.spot(skill)[0] - half, plan.spot(skill)[0] + half]
                    };
                    assert!(
                        names(Skill::Rank2)[0] >= 0 && names(Skill::Harvest)[1] < names(Skill::High)[0],
                        "{case}"
                    );
                    let end = if zones.upright { zones.width } else { plan.plate[0] };
                    assert!(names(Skill::High)[1] < end, "{case}");
                    let [below, step] = plan.rows();
                    let long = Skill::FIRST.into_iter().any(|skill| named(skill, plan.columns()).1.is_some());
                    let name = if long { below + step } else { NAME };
                    assert!(plan.tier >= name + LETTERS + RADIUS, "{case}");
                    assert!(plan.spot(Skill::Deep)[1] - RADIUS - LARGER >= zones.top, "{case}");
                    assert!(plan.low + plan.end <= zones.height - zones.bottom, "{case}");
                    for skill in Skill::FIRST {
                        let [[x, y, wide, high], [.., tall]] = plan.plate(game, skill);
                        assert!(
                            y > if zones.upright { plan.low + plan.end } else { 0 } && tall > 40,
                            "{case}: {skill}"
                        );
                        let apart = |[left, top, ..]: column::Place| y + high < top || x + wide < left;
                        assert!([plan.back, plan.learn].into_iter().all(apart), "{case}: {skill}");
                        assert!(x + wide <= zones.width && y + high <= zones.height, "{case}: {skill}");
                    }
                }
            }
        });
    }

    /// Who taps End turn twice does not learn.
    #[test]
    fn learn_takes_no_tap_at_once() {
        let game = table(5, "").shared.save.playing.unwrap();
        let zones = Zones::new(&PHONE);
        let mut tree = Tree::default();
        tree.open(&game);
        let [x, y, width, height] = Plan::new(&zones).learn;
        let scale = PHONE.scale() as f32;
        let (x, y) = ((x + width / 2) as f32 * scale, (y + height / 2) as f32 * scale);
        let tap = |tree: &mut Tree| {
            tree.touch(&game, &zones, Input::Press { id: 1, x, y });
            tree.touch(&game, &zones, Input::Release { id: 1, x, y })
        };
        assert_eq!(tap(&mut tree), Touched::Held);
        tree.step(&game, &zones, 0.4, false);
        assert!(matches!(tap(&mut tree), Touched::Learn(_)));
    }
}
