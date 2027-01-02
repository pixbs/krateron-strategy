//! The skills: each chain is the trail of a star around the planet of the match, which has gone out to the distance. There
//! only the colours of its lands are left of it. A plate shows what the one in hand does.

mod sky;
mod star;

use kit::column;
use kit::key::{ALONE, Form, Key as Cap, State as Next, Touch};
use kit::plate::{self, Told};
use kit::sprite::{Look, Paint, Sheet};
use kit::{Picture, Tone, bar, motion, shape, text};
use rules::{Command, Side, Skill, TileId, learnable, planets, skill_price};
use sky::Sky;

use super::Play;
use super::hand::{self, Hand, RED};
use super::hud::{Zones, sprite};
use super::line;
use super::stage::{Room, Stage};
use crate::ball::{self, Ball};
use crate::match_::{Match, PLAYER, colour};
use crate::place::{Main, Row, places};
use crate::scenes::Scene;
use crate::shown::Shown;
use crate::sound::Sound;
use crate::story;
use crate::words::{self, Named, named, word};
use crate::{Control, Input, Key, controls};

/// So long Learn takes no tap: a moment ago End turn stood there.
const WAITS: f64 = 300.0;
/// Learning, in milliseconds from the tap: the star hits the planet, the skill turns, what it opens turns, all is over.
const HITS: f64 = star::FALLS;
const TURNS: f64 = 880.0;
const OPENS: f64 = 1120.0;
const ENDS: f64 = 1700.0;
/// Opening, in milliseconds: the planet has flown to its place, so head, plate and keys are there, and all stands. Back
/// is the same way round in so many.
const FLIES: f64 = 650.0;
const STANDS: f64 = 1200.0;
const RETURNS: f64 = 700.0;
/// From so many times its last size on the planet is a plain ball, and how far the air lies above a ball.
const BALL: f64 = 1.5;
const AIR: f64 = 3.0;
/// When the first trail runs out from the planet, when each next one does, and how long it takes.
const RUNS: [f64; 3] = [400.0, 60.0, 440.0];
/// When its first skill is there, when each next one is, and how long it takes to flap over: parts of a trail.
const COMES: [f64; 3] = [0.1, 0.25, 0.4];
/// The one in hand is so much larger, and has a line around it.
const LARGER: i32 = 2;
/// From the edge of the plate to the small scene.
const FRAME: i32 = 5;
/// Capitals and figures.
const LETTERS: i32 = 9;
const LETTERS_BIG: i32 = 18;
/// From the price on the plate to the words behind it, and from one rival's stone to the next.
const PRICE: i32 = 32;
const STONE: i32 = 8;
/// So far outside the own trail that of the first rival runs, how wide it is, and from one to the next.
const BESIDE: [i32; 3] = [4, 2, 3];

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
    knows(game, PLAYER, skill)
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
fn why(skill: Skill, state: State) -> Option<String> {
    match state {
        State::Learnt | State::Open => None,
        State::Dear(ore) => Some(dear(ore)),
        State::Closed(before) => Some(closed(before)),
        State::Missing => missing(skill),
    }
}

fn dear(ore: i32) -> String {
    word!("skill.you-have", ore = ore)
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
enum Part {
    Skill(Skill),
    Back,
    Learn,
}

/// Where all stands, from `docs/interface.md`.
struct Plan {
    /// The room for the sky.
    field: column::Place,
    /// Left, top and width of the plate, and the edge it never reaches.
    plate: [i32; 3],
    floor: i32,
    /// Width and height of the scene. Upright it is as high as the plate.
    scene: [i32; 2],
    upright: bool,
    /// The top of the ore and the head.
    head: i32,
    back: column::Place,
    learn: column::Place,
}

impl Plan {
    fn new(zones: &Zones) -> Self {
        let Zones { width, height, upright, .. } = *zones;
        let main = places(zones, Main::Outside(2), Row::None, &Told::default()).main;
        let (back, learn) = (main[0], main[1]);
        if !upright {
            let (aside, lower) = ((width - 484).max(0) / 3, (height - 300).max(0) / 2);
            let left = 252 + aside;
            // Beside the keys, or above them where that is too narrow for words.
            let beside = learn[0] - 2 - left;
            let is_free = beside >= 110;
            let wide = if is_free { beside } else { width - 10 - left }.min(130);
            let mut plan = Self {
                field: [0, 28, left - 6, height - 32 - zones.bottom],
                plate: [left, 34 + lower, wide],
                floor: if is_free { height - 8.max(zones.bottom) } else { back[1] - 4 },
                scene: [wide - 2 * FRAME, 92],
                upright,
                head: 8,
                back,
                learn,
            };
            // Where long words need the height the scene is lower.
            plan.scene[1] -= (plan.most() - (plan.floor - 28)).clamp(0, 44);
            return plan;
        }
        let head = zones.top + 6;
        let side = ((width - 340) / 2).max(12);
        let with = |scene: [i32; 2]| {
            let mut plan = Self {
                field: [0, head + LETTERS_BIG + 2, width, 0],
                plate: [side, 0, width - 2 * side],
                floor: learn[1] - 4,
                scene,
                upright,
                head,
                back,
                learn,
            };
            // The sky never moves, whatever is learnt: the plate has room for the longest words.
            let most = plan.most();
            // What is left on a high screen stands above the sky and below the plate.
            let rest = (plan.floor - most - 6 - plan.field[1] - sky::HIGH).max(0) / 3;
            plan.field[1] += rest;
            plan.plate[1] = plan.floor - most - rest;
            plan.field[3] = plan.plate[1] - 6 - plan.field[1];
            plan
        };
        // Where long words leave the sky too little room the scene is smaller, and then there is none.
        let scenes = [if zones.low() { [68, 64] } else { [96, 76] }, [44, 64], [0; 2]];
        scenes.into_iter().map(with).find(|plan| plan.field[3] >= sky::LOW).unwrap_or_else(|| with([0; 2]))
    }

    /// How high the plate is at most, whatever is in hand.
    fn most(&self) -> i32 {
        let high = |skill: Skill| {
            let all = [State::Dear(99), State::Missing, State::Learnt].into_iter();
            let all = all.chain(skill.before().map(State::Closed));
            let theirs = Some((3, word!("skill.have-it")));
            all.map(|state| self.plate(skill, state, theirs)[0][3]).max().unwrap_or(0)
        };
        Skill::ALL.into_iter().map(high).max().unwrap_or(0)
    }

    /// How wide the words on the plate can be.
    fn room(&self) -> i32 {
        let beside = if self.upright && self.scene[0] > 0 { self.scene[0] + FRAME } else { 0 };
        self.plate[2] - beside - 2 * plate::FREE
    }

    /// How high the plate is with so many rows below the name.
    fn tall(&self, rows: i32) -> i32 {
        let words = LETTERS + rows * text::line_height(false) + 2 * plate::FREE;
        let [_, scene] = self.scene;
        if self.upright { words.max(scene + 2 * FRAME) } else { words + scene + FRAME }
    }

    /// The plate of a skill, and the scene that plays in it.
    /// `theirs`: how many rivals have it, and the words for it in the last row.
    fn plate(&self, skill: Skill, state: State, theirs: Option<(usize, &str)>) -> [column::Place; 2] {
        let ending = ending(skill, state);
        let ends = ending.as_ref().map_or(0, |words| text::rows(words, self.room()));
        let price = i32::from(has_price(state) && !self.has_one_row(ending.as_deref()));
        let has = theirs.map_or(0, |(many, words)| text::rows(words, self.room() - beside(many)));
        let high = self.tall(text::rows(line(skill), self.room()) + ends + price + has);
        let ([x, y, wide], [scene, tall]) = (self.plate, self.scene);
        let y = y.min(self.floor - high);
        let tall = if self.upright { high - 2 * FRAME } else { tall };
        [[x, y, wide, high], [x + FRAME, y + FRAME, scene, tall]]
    }

    /// Whether the last words stand behind the price.
    fn has_one_row(&self, words: Option<&str>) -> bool {
        words.is_some_and(|words| text::width(words, false) + PRICE <= self.room())
    }
}

/// Something is learnt just now.
struct Moment {
    skill: Skill,
    ms: f64,
    /// What was seen before, and the ore before and after.
    was: Vec<State>,
    ore: [i32; 2],
}

/// The finger that is down, what it touched, and whether it is still there.
type Held = (u32, Part, bool);

/// Where the planet is on its way.
#[derive(Default)]
struct Way {
    /// Its circle in the match, and its circle now.
    near: Option<[f64; 3]>,
    now: [f64; 3],
    /// The last room in which it was painted.
    room: Option<Room>,
    /// It as a plain ball, if it is one now: of this radius.
    ball: Option<(i32, Vec<ball::Spot>)>,
    ground: Option<Ball>,
}

/// The tree as it moves, and the finger on it. The default is not on the screen.
#[derive(Default)]
pub(crate) struct Tree {
    /// The skill in hand, as long as there is a tree.
    hand: Option<Skill>,
    /// Milliseconds since it was called.
    ms: f64,
    held: Option<Held>,
    /// What is under the mouse.
    over: Option<Part>,
    moment: Option<Moment>,
    shaken: Option<f64>,
    /// Back, and whether Learn is there.
    flaps: motion::Flaps<bool>,
    /// Less motion: nothing beats.
    still: bool,
    /// The small scene, and what it is about.
    shown: Option<(Skill, Shown)>,
    /// How much of the opening has gone by, in milliseconds: 0 as in the match.
    flight: f64,
    way: Way,
    /// To be heard now.
    pub sounds: Vec<Sound>,
    moves: bool,
}

impl Tree {
    /// Nothing happens where nothing can be learnt.
    pub fn open(&mut self, game: &Match) {
        self.close();
        self.hand = cheapest(game).or(found(game).first().copied());
    }

    /// Open for long.
    fn with(hand: Option<Skill>) -> Self {
        Self { hand, flight: if hand.is_some() { STANDS } else { 0.0 }, ..Self::default() }
    }

    /// The planet comes back.
    pub fn close(&mut self) {
        *self = Self { flight: self.flight, way: std::mem::take(&mut self.way), ..Self::default() };
    }

    /// It answers, and the screen is its own.
    pub fn is_open(&self) -> bool {
        self.hand.is_some()
    }

    /// The planet is not where the match has it: nothing of the match is seen but it.
    pub fn is_far(&self) -> bool {
        self.flight > 0.0
    }

    /// The flight ends at once.
    pub fn hurry(&mut self) {
        (self.flight, self.moves) = (if self.is_open() { STANDS } else { 0.0 }, true);
    }

    /// Goes on with the flight, before the planet gets its room. True while it lasts.
    pub fn fly(&mut self, seconds: f64, still: bool) -> bool {
        let to = if self.is_open() { STANDS } else { 0.0 };
        let (flies, way) = (self.flight != to, seconds * 1000.0);
        self.flight = match () {
            () if still || !flies => to,
            () if self.is_open() => (self.flight + way).min(STANDS),
            () => (self.flight - way * STANDS / RETURNS).max(0.0),
        };
        flies
    }

    /// The room of the planet on its way: it grows smaller evenly to the eye. Once it is a ball nothing is painted anew.
    pub fn room(&mut self, game: &Match, stage: Option<&Stage>, zones: &Zones, room: Room) -> Room {
        let Some(stage) = stage.filter(|_| self.is_far()) else {
            self.way = Way::default();
            return room;
        };
        let sky = Sky::new(Plan::new(zones).field);
        let to = [sky.planet[0].into(), sky.planet[1].into(), f64::from(sky.ground) + AIR];
        self.way.near = self.way.near.or_else(|| stage.air());
        let (from, part) = (self.way.near.unwrap_or(to), self.gone());
        let wide = from[2].powf(1.0 - part) * to[2].powf(part);
        // The middle goes as far as the size has changed: one movement, as if one went away from it.
        let gone = if from[2] == to[2] { 1.0 } else { (from[2] - wide) / (from[2] - to[2]) };
        let [x, y] = [0, 1].map(|k| from[k] + (to[k] - from[k]) * gone);
        self.way.now = [x, y, wide];
        if wide > to[2] * BALL {
            self.way.ball = None;
            return *self.way.room.insert(stage.room_for([x, y, wide], room));
        }
        let radius = (wide - AIR).round() as i32;
        if self.way.ball.as_ref().is_none_or(|(known, _)| *known != radius) {
            let ground = self.way.ground.get_or_insert_with(|| Ball::new(game.state().n));
            self.way.ball = Some((radius, stage.ball(game.state(), ground, radius)));
        }
        self.way.room.unwrap_or(room)
    }

    /// Nothing but the colours of its lands is left of the planet.
    pub fn is_ball(&self) -> bool {
        self.way.ball.is_some()
    }

    /// How far the planet is on its way, slow at both ends.
    fn gone(&self) -> f64 {
        let part = (self.flight / FLIES).min(1.0);
        part * part * (3.0 - 2.0 * part)
    }

    /// How much of the trail of a chain has come up.
    fn risen(&self, chain: usize) -> f64 {
        let [first, next, long] = RUNS;
        ((self.flight - first - next * chain as f64) / long).clamp(0.0, 1.0)
    }

    /// How much of a skill is there: below 0 its trail has not come to it yet.
    fn comes(&self, skill: Skill) -> f64 {
        let (chain, tier) = skill.place();
        (self.risen(chain) - COMES[0] - COMES[1] * tier as f64) / COMES[2]
    }

    /// What is seen of a skill: while the star falls that of before.
    fn seen(&self, game: &Match, skill: Skill) -> State {
        match &self.moment {
            Some(moment) if moment.ms < if moment.skill == skill { TURNS } else { OPENS } => {
                moment.was[skill as usize]
            }
            _ => state(game, skill),
        }
    }

    /// Goes on by some seconds. True if there is something new to draw.
    pub fn step(&mut self, game: &Match, zones: &Zones, seconds: f64, still: bool) -> bool {
        let Some(skill) = self.hand else { return self.is_far() };
        let ms = seconds * 1000.0;
        self.ms += ms;
        self.still = still;
        self.shaken = self.shaken.map(|before| before + ms).filter(|ms| *ms < 240.0);
        if let Some(moment) = &mut self.moment {
            let before = moment.ms;
            moment.ms = if still { ENDS } else { before + ms };
            for (at, sound) in [(HITS, Sound::Build), (TURNS, Sound::Rank)] {
                self.sounds.extend((before < at && moment.ms >= at).then_some(sound));
            }
        }
        let was = self.moment.is_some();
        self.moment.take_if(|moment| moment.ms >= ENDS);
        let seen = self.seen(game, skill);
        let stands = self.flight >= FLIES;
        let learns = stands && seen == State::Open && self.moment.is_none();
        self.flaps.turn(self.ms, still, [stands, learns]);
        let moves = self.flaps.moves(self.ms) || self.shaken.is_some() || was || self.flight < STANDS;

        if self.shown.as_ref().is_none_or(|(of, _)| *of != skill) {
            self.shown = Some((skill, Shown::skill(skill)));
        }
        let plan = Plan::new(zones);
        let theirs = theirs(game, skill);
        let [_, place] =
            plan.plate(skill, seen, theirs.as_ref().map(|(sides, words)| (sides.len(), &**words)));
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
        if self.moves || self.is_far() && !self.is_open() { Some(1.0 / 60.0) } else { shown() }
    }

    fn part(&self, game: &Match, zones: &Zones, [x, y]: [i32; 2]) -> Option<Part> {
        let on = |[left, top, width, height]: column::Place| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        let plan = Plan::new(zones);
        let key = self.keys(game, &plan).into_iter().find(|(_, place)| on(*place)).map(|(part, _)| part);
        key.or_else(|| {
            let sky = Sky::new(plan.field);
            Skill::ALL.into_iter().find(|skill| on(sky.place(*skill))).map(Part::Skill)
        })
    }

    /// The keys that can be tapped, and where.
    fn keys(&self, game: &Match, plan: &Plan) -> Vec<(Part, column::Place)> {
        let learn = self.hand.filter(|skill| self.moment.is_none() && state(game, *skill) == State::Open);
        let learn = learn.map(|_| (Part::Learn, plan.learn));
        [(Part::Back, plan.back)].into_iter().chain(learn).collect()
    }

    /// Nothing goes past it: the planet is away.
    pub fn touch(&mut self, game: &Match, zones: &Zones, input: Input) -> Touched {
        let pixel = |x: f32, y: f32| <[i32; 2]>::from(zones.pixel(x, y));
        match input {
            Input::Press { id, x, y } if self.held.is_none() => {
                self.over = None;
                // A tap ends the flight or the moment, and does nothing else.
                if self.flight < FLIES {
                    self.hurry();
                    return Touched::Held;
                }
                if self.skips() {
                    return Touched::Held;
                }
                let Some(part) = self.part(game, zones, pixel(x, y)) else { return Touched::Held };
                if part == Part::Learn && self.ms < WAITS {
                    return Touched::Held;
                }
                (self.held, self.moves) = (Some((id, part, true)), true);
                if let Part::Skill(skill) = part { self.take(skill) } else { Touched::Held }
            }
            Input::Move { id, x, y } => {
                let under = self.part(game, zones, pixel(x, y));
                if let Some((_, part, on)) = self.held.as_mut().filter(|(finger, ..)| *finger == id) {
                    *on = under == Some(*part);
                    self.moves = true;
                }
                Touched::Held
            }
            Input::Release { id, x, y } => {
                let under = self.part(game, zones, pixel(x, y));
                let held = self.held.take_if(|(finger, ..)| *finger == id);
                self.moves |= held.is_some();
                match held.map(|(_, part, _)| part).filter(|part| Some(*part) == under) {
                    Some(Part::Back) => Touched::Back,
                    Some(Part::Learn) => self.learn(game),
                    _ => Touched::Held,
                }
            }
            Input::Cancel { id } => {
                self.moves |= self.held.take_if(|(finger, ..)| *finger == id).is_some();
                Touched::Held
            }
            Input::Hover { x, y } => {
                let over = self.part(game, zones, pixel(x, y));
                self.moves |= over != self.over;
                self.over = over;
                Touched::Held
            }
            _ => Touched::Held,
        }
    }

    /// Ends what is seen after Learn. False: nothing was learnt just now.
    fn skips(&mut self) -> bool {
        let Some(moment) = self.moment.take() else { return false };
        self.sounds.extend((moment.ms < HITS).then_some(Sound::Build));
        self.moves = true;
        true
    }

    fn take(&mut self, skill: Skill) -> Touched {
        if self.hand == Some(skill) {
            return Touched::Held;
        }
        self.skips();
        (self.hand, self.shaken, self.moves) = (Some(skill), None, true);
        Touched::Chose
    }

    /// Learns the one in hand.
    pub fn learn(&mut self, game: &Match) -> Touched {
        let (Some(skill), Some((base, ore))) = (self.hand, payer(game)) else { return Touched::Held };
        if self.skips() {
            return Touched::Held;
        }
        match state(game, skill) {
            State::Learnt => Touched::Held,
            State::Open => {
                let was = Skill::ALL.map(|skill| state(game, skill)).to_vec();
                let ore = [ore, ore - price(game, skill)];
                self.moment = Some(Moment { skill, ms: 0.0, was, ore });
                self.sounds.push(Sound::Claim(4));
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
        let all = Skill::CHAINS.concat();
        let place = all.iter().position(|skill| Some(*skill) == self.hand).map_or(0, |at| at + 1);
        self.take(all[place % all.len()])
    }

    /// An arrow: the next one of the chain, or the chain beside it.
    pub fn go(&mut self, key: Key) -> Touched {
        let Some((chain, tier)) = self.hand.map(Skill::place) else { return Touched::Held };
        let (chain, tier) = match key {
            Key::Left => (chain.saturating_sub(1), tier),
            Key::Right => ((chain + 1).min(Skill::CHAINS.len() - 1), tier),
            Key::Up => (chain, tier + 1),
            _ => (chain, tier.saturating_sub(1)),
        };
        let chain = Skill::CHAINS[chain];
        self.take(chain[tier.min(chain.len() - 1)])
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
        let sky = Sky::new(plan.field);
        let tile = |skill| Control { name: said(game, skill), place: sky.place(skill), on: true };
        let key = |(part, place)| match part {
            Part::Learn => Control { name: word!("key.learn").into(), place, on: true },
            _ => Control { name: word!("key.back").into(), place, on: true },
        };
        let keys = self.keys(game, &plan).into_iter().map(key);
        Skill::ALL.into_iter().map(tile).chain(keys).collect()
    }

    /// The one in hand, in words, and what stands on the plate.
    pub fn said(&self, game: &Match) -> String {
        let words = |skill| {
            let why = why(skill, state(game, skill)).unwrap_or_default();
            words::said(&[said(game, skill), words::sentences([line(skill), &why])])
        };
        self.hand.map_or(String::new(), words)
    }

    /// Night spreads from the planet, with the trails of all stars in it.
    pub fn draw_night(&self, picture: &mut Picture, stage: &Stage, zones: &Zones) {
        let ([x, y, wide], ball) = (self.way.now, &self.way.ball);
        let mut night = Picture::new(picture.width, picture.height, Tone::Night);
        let plan = Plan::new(zones);
        Sky::new(plan.field).night(&mut night);
        // No star runs through words.
        let head = [0, plan.head, night.width as i32, LETTERS_BIG];
        for [x, y, wide, high] in [head, plan.back, plan.learn] {
            night.fill(x, y, wide, high, Tone::Night);
        }
        let part = (self.flight / FLIES * 1.4).min(1.0);
        let dusk = wide + part * part * (picture.width + picture.height) as f64;
        for (i, tone) in picture.tones.iter_mut().enumerate() {
            let at = [i % night.width, i / night.width];
            let far = (at[0] as f64 - x).hypot(at[1] as f64 - y);
            if far <= dusk && (ball.is_some() || stage.is_sky(at.map(|at| at as i32))) {
                *tone = night.tones[i];
            }
        }
        if part > 0.5 {
            picture.sky = Tone::Night;
        }
        if let Some((_, spots)) = ball {
            ball::draw(picture, spots, [x, y].map(|at| at.round() as i32));
        }
    }

    /// On the night, around the planet.
    pub fn draw(&self, picture: &mut Picture, game: &Match, zones: &Zones) {
        let plan = Plan::new(zones);
        let sky = Sky::new(plan.field);
        for chain in 0..Skill::CHAINS.len() {
            self.draw_trail(picture, game, &sky, chain);
        }
        let falls = [sky.planet[0] + sky.ground / 2, sky.planet[1]];
        if let Some(moment) = &self.moment {
            star::draw_ring(picture, falls, moment.ms - HITS);
        }
        let rest = Skill::ALL.into_iter().filter(|skill| Some(*skill) != self.hand);
        for skill in rest.chain(self.hand) {
            self.draw_skill(picture, game, &sky, skill);
        }
        // A stone where the trail of a rival ends: its cuts tell the sides apart without their colours.
        for (row, side) in (0..).zip(others(game)) {
            let last = |chain: &&[Skill]| chain.iter().rfind(|skill| knows(game, side, **skill)).copied();
            let ends = Skill::CHAINS.iter().filter_map(last);
            for skill in ends.filter(|skill| self.comes(*skill) >= 1.0) {
                // Outside the line around the one in hand.
                let more = if self.hand == Some(skill) { LARGER + 2 } else { 0 };
                let [x, y] = sky.spot(skill);
                bar::stone(
                    picture,
                    [x + sky.radius - 3 + more, y - 10 + 10 * row, 7, 9],
                    Some(colour(game.state(), side)),
                );
            }
        }
        if let Some(moment) = &self.moment {
            star::draw(picture, falls, moment.ms - HITS);
        }
        let Some(hand) = self.hand.filter(|_| self.flight >= FLIES) else { return };
        self.draw_head(picture, game, zones, &plan);
        self.draw_plate(picture, game, &plan, hand);
        if let Some((_, shown)) = self.shown.as_ref().filter(|_| plan.scene[0] > 0) {
            shown.draw(picture);
        }
        let ms = if self.still { 0.0 } else { self.ms };
        let touch = |part| match &self.held {
            Some((_, held, true)) if *held == part => Touch::Pressed,
            None if self.over == Some(part) => Touch::Over,
            _ => Touch::None,
        };
        let key =
            |part, sign, word| Cap { sign, word, room: ALONE, touch: touch(part), ms, ..Cap::default() };
        key(Part::Back, "back", word!("key.back")).appear(picture, plan.back, self.flaps.ms(0, self.ms));
        if state(game, hand) == State::Open && self.moment.is_none() {
            let learn =
                Cap { form: Form::Star, state: Next::Next, ..key(Part::Learn, "", word!("key.learn")) };
            learn.appear(picture, plan.learn, self.flaps.ms(1, self.ms));
        }
    }

    /// Its star has run as far as the chain is learnt, and beside it those of the rivals. That of the one in hand is a
    /// whole line.
    fn draw_trail(&self, picture: &mut Picture, game: &Match, sky: &Sky, chain: usize) {
        let skills = Skill::CHAINS[chain];
        let (start, end) = (sky.start(chain), sky.down(skills[skills.len() - 1]));
        let risen = start + (f64::from(end - start) * self.risen(chain)) as i32;
        let chosen = self.hand.is_some_and(|skill| skill.place().0 == chain);
        let dark = |step: i32| match chosen {
            true => Some((1, Tone::Glacier)),
            false => (step % 4 < 2).then_some((1, Tone::Shade)),
        };
        sky.arc(picture, chain, [start, risen], 0, dark);
        for (row, side) in (0..).zip(others(game)) {
            let Some(last) = skills.iter().rfind(|skill| knows(game, side, **skill)) else { continue };
            let [first, wide, next] = BESIDE;
            let line = |_: i32| Some((wide, Tone::side(colour(game.state(), side))));
            sky.arc(picture, chain, [start, sky.down(*last).max(risen)], first + next * row, line);
        }
        let mut from = start;
        for &skill in skills {
            let long = sky.down(skill) - from;
            let light = match &self.moment {
                Some(moment) if moment.skill == skill => {
                    ((moment.ms - HITS) / (TURNS - HITS)).clamp(0.0, 1.0)
                }
                _ => f64::from(u8::from(has(game, skill))),
            };
            let begins = from == start;
            let lit = |step: i32| Some(if begins && step < 8 { (1, Tone::Glacier) } else { (3, Tone::Snow) });
            let to = (from + (f64::from(long) * light) as i32).max(risen);
            sky.arc(picture, chain, [from, to], 0, lit);
            from += long;
        }
    }

    /// Its hexagon. It is there once its trail has come to it.
    fn draw_skill(&self, picture: &mut Picture, game: &Match, sky: &Sky, skill: Skill) {
        let comes = self.comes(skill);
        if comes < 0.0 {
            return;
        }
        let (chosen, state) = (self.hand == Some(skill) && self.flight >= FLIES, self.seen(game, skill));
        let (face, border, ink) = match state {
            State::Learnt => (Tone::Snow, Tone::Snow, Tone::Night),
            State::Open => (Tone::Shade, Tone::Snow, Tone::Snow),
            State::Dear(_) => (Tone::Night, Tone::Glacier, Tone::Glacier),
            State::Closed(_) | State::Missing => (Tone::Night, Tone::Shade, Tone::Shade),
        };
        let [x, y] = sky.spot(skill);
        let x = x + self.shaken.filter(|_| chosen).map_or(0, motion::shake);
        let radius = sky.radius + if chosen { LARGER } else { 0 };
        // What changes flaps over, and what opens sends out a ring.
        let changed = self.moment.as_ref().filter(|moment| {
            std::mem::discriminant(&moment.was[skill as usize]) != std::mem::discriminant(&state)
        });
        let since = changed
            .map_or(f64::INFINITY, |moment| moment.ms - if moment.skill == skill { TURNS } else { OPENS });
        if since < 400.0 && !matches!(state, State::Dear(_)) {
            let tone = if since < 200.0 { Tone::Snow } else { Tone::Glacier };
            star::ring(picture, [x, y], radius + 2 + (since / 30.0) as i32, tone);
        }
        let ms = if comes < 1.0 { since.min(comes * motion::FLAP) } else { since };
        motion::flap(picture, [x - radius, y - radius, 2 * radius, 2 * radius], ms, |picture| {
            if chosen {
                shape::hexagon(picture, [x, y], radius + 2, [Tone::Night, Tone::Snow]);
                shape::hexagon(picture, [x, y], radius, [face, Tone::Night]);
            } else {
                shape::hexagon(picture, [x, y], radius, [face, border]);
            }
            let sign = sprite(Sheet::Signs, if state == State::Missing { "guide" } else { drawing(skill) });
            let paint = Paint { ink: Some(ink), ..Paint::default() };
            sign.draw(picture, x - sign.width / 2, y - sign.height / 2, paint);
        });
        // What is missing is ore.
        if matches!(state, State::Dear(_)) && comes >= 1.0 {
            let paint = Paint { look: Look::Off, ..Paint::default() };
            sprite(Sheet::Signs, "ore").draw(picture, x + radius / 2 - 2, y + radius / 2 - 3, paint);
        }
    }

    /// The ore of the base that pays, and the head.
    fn draw_head(&self, picture: &mut Picture, game: &Match, zones: &Zones, plan: &Plan) {
        let y = plan.head;
        if let Some((base, now)) = payer(game) {
            let next = game.answers().forecast.state.stores.get(&base).map_or(0, |store| store.ore) - now;
            // It is paid when the star hits.
            let now = self.moment.as_ref().map_or(now, |moment| moment.ore[usize::from(moment.ms >= HITS)]);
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
        let title = word!("skills.title");
        let right = if zones.upright { zones.width } else { plan.plate[0] } - 12;
        text::line(picture, title, right - text::width(title, true), y, true, Tone::Snow);
    }

    /// The plate of the one in hand: a scene, its name, what it does, its price, and why it cannot be learnt now.
    fn draw_plate(&self, picture: &mut Picture, game: &Match, plan: &Plan, skill: Skill) {
        let state = self.seen(game, skill);
        let theirs = theirs(game, skill);
        let [place, [left, top, wide, high]] =
            plan.plate(skill, state, theirs.as_ref().map(|(sides, words)| (sides.len(), &**words)));
        plate::bare(picture, place);
        let (x, mut y) = match plan.upright {
            true if wide > 0 => (left + wide + plate::FREE, place[1] + plate::FREE),
            true => (place[0] + plate::FREE, place[1] + plate::FREE),
            false => (place[0] + plate::FREE, top + high + plate::FREE),
        };
        let row = text::line_height(false);
        text::line(picture, name(skill).text, x, y, false, Tone::Night);
        y += row + text::words(picture, line(skill), x, y + row, plan.room(), Tone::Shade) * row;
        let (words, mut left) = (ending(skill, state), x);
        if has_price(state) {
            let price = self
                .moment
                .as_ref()
                .map_or_else(|| price(game, skill), |moment| moment.ore[0] - moment.ore[1]);
            let price = price.to_string();
            text::line(picture, &price, x, y, false, Tone::Night);
            let right = x + text::width(&price, false) + 3;
            sprite(Sheet::Signs, "ore").draw(picture, right, y - 2, Paint::default());
            if plan.has_one_row(words.as_deref()) {
                left += PRICE;
            } else if words.is_some() {
                y += row;
            }
        }
        if let Some(words) = words {
            y += text::words(picture, &words, left, y, plan.room(), Tone::Night) * row;
        } else if has_price(state) {
            y += row;
        }
        if let Some((sides, words)) = theirs {
            for (at, side) in (0..).zip(&sides) {
                bar::stone(picture, [x + STONE * at, y, 7, 9], Some(colour(game.state(), *side)));
            }
            let beside = beside(sides.len());
            text::words(picture, &words, x + beside, y, plan.room() - beside, Tone::Night);
        }
    }
}

/// From the first of so many stones to the words behind them.
fn beside(many: usize) -> i32 {
    STONE * many as i32 + 3
}

/// The rivals that have learnt it, if any, and the words for it. Of several the stones before them say who.
fn theirs(game: &Match, skill: Skill) -> Option<(Vec<Side>, String)> {
    let sides = rivals(game, skill);
    let words = match sides[..] {
        [] => return None,
        [side] => word!("skill.has-it", side = line::side(game.state(), side)),
        _ => word!("skill.have-it").into(),
    };
    Some((sides, words))
}

/// The plate says the price where ore is all that is asked for.
fn has_price(state: State) -> bool {
    matches!(state, State::Open | State::Dear(_))
}

/// The last words of the plate.
fn ending(skill: Skill, state: State) -> Option<String> {
    if state == State::Learnt { Some(word!("skill.learnt").into()) } else { why(skill, state) }
}

/// The rivals the player has met: in fog those of whom he has seen land or a unit.
fn others(game: &Match) -> impl Iterator<Item = Side> {
    let (state, known) = (game.state(), rules::known(game.state(), PLAYER));
    let is_met = move |side: Side| {
        let is_his =
            |tile: &rules::Tile| tile.side == Some(side) || tile.unit.is_some_and(|unit| unit.side == side);
        state.fog.is_none() || known.tiles.iter().any(is_his)
    };
    state.sides.iter().copied().filter(move |side| *side != PLAYER && is_met(*side))
}

fn knows(game: &Match, side: Side, skill: Skill) -> bool {
    game.state().learnt[side as usize].contains(&skill)
}

/// Those of them that have learnt it.
fn rivals(game: &Match, skill: Skill) -> Vec<Side> {
    others(game).filter(|side| knows(game, *side, skill)).collect()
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

const ALL: &str = "skills rank2 rank3 panels crossing again drill harvest deep tower high gate walk ram landing bright \
    ember gardener salvage barter callup";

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
        let found = "skills red rank2 rank3 panels crossing again drill harvest deep tower high walk ram bright ember \
            salvage barter";
        let learnt = "learnt red rank2 panels crossing drill walk bright";
        scene(
            16,
            &format!(
                "{found}\n{learnt}\nskills blue rank2 rank3 drill harvest\nlearnt blue rank2 drill harvest"
            ),
            Some(Skill::Harvest),
        )
    }),
    ("skills-first", || scene(5, "skills red rank2 panels drill tower walk", Some(Skill::Rank2))),
    ("skills-all", || {
        let yellow = "sides red yellow blue\nyellow 2 3\nbase 2\nyellow rank1 3";
        let learnt = ALL.replacen("skills", "learnt red", 1);
        let theirs =
            "learnt yellow rank2 panels crossing again\nlearnt blue rank2 rank3 panels crossing again";
        scene(23, &format!("{yellow}\n{ALL}\n{learnt}\n{theirs}"), Some(Skill::Again))
    }),
    ("skills-dear", || scene(7, &format!("{ALL}\nlearnt red drill"), Some(Skill::Harvest))),
];

#[cfg(test)]
mod tests {
    use rules::apply;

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
            (Key::Next, Skill::Panels),
            (Key::Right, Skill::Drill),
            (Key::Up, Skill::Harvest),
            (Key::Up, Skill::Deep),
            (Key::Right, Skill::Gate),
            (Key::Left, Skill::Deep),
            (Key::Left, Skill::Again),
            (Key::Left, Skill::Rank3),
            (Key::Right, Skill::Crossing),
            (Key::Down, Skill::Panels),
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
            assert!((0..150).any(|_| {
                tree.fly(1.0 / 60.0, false);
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

    /// Phones, tablets and windows, in every language: no word lies on another or on a hexagon, no hexagon on another, on
    /// the plate or beyond the edge.
    #[test]
    fn all_stands_apart_on_every_screen() {
        const SCREENS: [(u32, u32, f32, f32, f32); 10] = [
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
        crate::words::in_each(|| {
            for (width, height, density, above, below) in SCREENS {
                let zones = Zones::new(&Screen { width, height, density, covered: [above, 0.0, below, 0.0] });
                let (plan, sky) = (Plan::new(&zones), Sky::new(Plan::new(&zones).field));
                let case = format!("{} x {}, sky {:?}", zones.width, zones.height, plan.field);
                assert!(plan.field[3] >= sky::LOW, "{case}");
                // The one in hand is larger.
                let (radius, more) = (sky.radius, LARGER + 2);
                let (right, low) =
                    if zones.upright { (zones.width, plan.plate[1]) } else { (plan.plate[0], zones.height) };
                let title = text::width(word!("skills.title"), true);
                let head = [right - 12 - title, plan.head + LETTERS_BIG];
                assert!(head[0] > 90, "{case}: the head comes too near to the ore");
                for (i, skill) in Skill::ALL.into_iter().enumerate() {
                    let [x, y] = sky.spot(skill);
                    let half = (radius + more) * 87 / 100;
                    assert!(x - half >= 0 && x + half <= right, "{case}: {skill} beyond the edge");
                    assert!(y + radius + more <= low, "{case}: {skill} under the plate");
                    assert!(y - radius - more >= head[1], "{case}: {skill} under the head");
                    for other in &Skill::ALL[..i] {
                        let [u, v] = sky.spot(*other);
                        let [across, down] = [(x - u).abs(), (y - v).abs()].map(f64::from);
                        let both = f64::from(2 * radius) * 0.866;
                        let apart = across > both || across * 0.5 + down * 0.866 > both;
                        assert!(apart, "{case}: {skill} on {other}");
                    }
                    for state in [State::Open, State::Dear(99), State::Missing, State::Learnt] {
                        let theirs = Some((3, word!("skill.have-it")));
                        let [[x, y, wide, high], _] = plan.plate(skill, state, theirs);
                        let apart = |[left, top, ..]: column::Place| y + high < top || x + wide < left;
                        assert!([plan.back, plan.learn].into_iter().all(apart), "{case}: {skill}");
                        assert!(y >= if zones.upright { plan.plate[1] } else { 0 }, "{case}: {skill}");
                        assert!(x + wide <= zones.width && y + high <= zones.height, "{case}: {skill}");
                    }
                }
            }
        });
    }

    /// The planet goes out in 650 ms, is a ball there, and comes back as it was. A tap ends the way.
    #[test]
    fn the_planet_goes_out_and_comes_back() {
        let game = table(5, "").shared.save.playing.unwrap();
        let (mut tree, zones) = (Tree::default(), Zones::new(&PHONE));
        let (mut stage, near) = (Stage::new(game.state()), Room::of(&zones));
        stage.step(0.0, near, true);
        let begins = stage.air().unwrap();
        tree.open(&game);
        let mut sizes = vec![begins[2]];
        for _ in 0..40 {
            tree.fly(1.0 / 60.0, false);
            stage.step(1.0 / 60.0, tree.room(&game, Some(&stage), &zones, near), true);
            if !tree.is_ball() {
                let off = stage.air().unwrap()[2] - tree.way.now[2];
                assert!(off.abs() <= 1.5, "painted {off} too large");
            }
            sizes.push(tree.way.now[2]);
        }
        assert!(sizes.is_sorted_by(|a, b| a >= b), "{sizes:?}");
        let sky = Sky::new(Plan::new(&zones).field);
        let there = [sky.planet[0], sky.planet[1], sky.ground + AIR as i32].map(f64::from);
        assert_eq!(tree.way.now.map(f64::round), there);
        assert!(tree.is_ball());
        tree.close();
        assert!(!tree.is_open() && tree.is_far());
        tree.hurry();
        stage.step(0.0, tree.room(&game, Some(&stage), &zones, near), true);
        assert!(!tree.is_far() && !tree.is_ball());
        assert_eq!(stage.air().unwrap(), begins);
    }

    /// What is learnt is seen when the star has hit. A tap ends that, and does nothing else.
    #[test]
    fn a_star_falls_when_a_skill_is_learnt() {
        let game = |ore, more| table(ore, more).shared.save.playing.unwrap();
        let (before, after) = (game(5, ""), game(1, "learnt red drill"));
        let (mut tree, zones) = (Tree::with(Some(Skill::Drill)), Zones::new(&PHONE));
        assert_eq!(tree.learn(&before), Touched::Learn(Command::Learn(40, Skill::Drill)));
        tree.step(&after, &zones, 0.3, false);
        assert_eq!(tree.seen(&after, Skill::Drill), State::Open);
        assert_eq!(tree.seen(&after, Skill::Harvest), State::Closed(Skill::Drill));
        let back = Plan::new(&zones).back;
        let scale = PHONE.scale() as f32;
        let (x, y) = ((back[0] + 20) as f32 * scale, (back[1] + 20) as f32 * scale);
        tree.touch(&after, &zones, Input::Press { id: 1, x, y });
        assert_eq!(tree.touch(&after, &zones, Input::Release { id: 1, x, y }), Touched::Held);
        assert_eq!(tree.seen(&after, Skill::Drill), State::Learnt);
        assert!(matches!(tree.seen(&after, Skill::Harvest), State::Dear(_)));
    }

    /// In fog nothing is told of a rival nobody has seen.
    #[test]
    fn only_a_rival_one_has_met_shows_what_he_has_learnt() {
        for (fog, met) in
            [("", vec![Side::Blue]), ("\nfog", vec![]), ("\nfog\nknown red now 35", vec![Side::Blue])]
        {
            let game = table(5, &format!("learnt blue rank2{fog}")).shared.save.playing.unwrap();
            assert_eq!(rivals(&game, Skill::Rank2), met, "{fog}");
        }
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
        tree.fly(0.0, true);
        let tap = |tree: &mut Tree| {
            tree.touch(&game, &zones, Input::Press { id: 1, x, y });
            tree.touch(&game, &zones, Input::Release { id: 1, x, y })
        };
        assert_eq!(tap(&mut tree), Touched::Held);
        tree.step(&game, &zones, 0.4, false);
        assert!(matches!(tap(&mut tree), Touched::Learn(_)));
    }
}
