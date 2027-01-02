//! A sketch for 2.0: twenty skills in seven chains, as a sky, an organ or a hive, and a plate that shows what the one in
//! hand does. It covers the planet. The ten new skills can be learnt here and change nothing in the match.

mod hive;
mod organ;
mod sky;
mod still;

use std::cell::Cell;

use kit::column;
use kit::key::{ALONE, BELOW, Form, Key as Cap, State as Next, Touch};
use kit::plate::{self, Told};
use kit::sprite::{Look, Paint, Sheet};
use kit::{Picture, Tone, bar, motion, shape, text};
use planet::Vec3;
use rules::{Command, Level, Rival, Side, Skill, TileId, campaign, learnable, planets, skill_price};

use super::Play;
use super::hand::{self, Hand};
use super::hud::{Zones, sprite};
use super::stage::{Room, Stage};
use crate::ball::{self, Ball};
use crate::match_::{Match, PLAYER};
use crate::place::{Main, Row, places};
use crate::scenes::Scene;
use crate::shown::Shown;
use crate::sound::Sound;
use crate::space::{Camera, Star, draw_star, draw_stars, star};
use crate::story;
use crate::words::{self, Named, named, word};
use crate::{Control, Input, Key, controls};

/// So long Learn takes no tap: a moment ago End turn stood there.
const WAITS: f64 = 300.0;
/// Learning, in milliseconds from the tap: the star hits the planet, the skill turns, what it opens turns, all is over.
const HITS: f64 = 520.0;
const TURNS: f64 = 880.0;
const OPENS: f64 = 1120.0;
const ENDS: f64 = 1650.0;
/// Seconds the planet flies away, and comes back.
const FLIES: f64 = 0.65;
const RETURNS: f64 = 0.45;
/// So many times its last size the planet becomes a ball, and how far the air lies above a ball.
const BALL: f64 = 1.5;
const AIR: f64 = 3.0;
/// When the first trail begins, when keys and plate are there, and when all has come.
const RUNS: f64 = 380.0;
const STANDS: f64 = 620.0;
const CAME: f64 = 1200.0;
/// The one in hand is so much larger.
const LARGER: i32 = 3;
/// From this radius on a sign is big.
const BIG: i32 = 16;
/// From the edge of the plate to the small scene.
const FRAME: i32 = 5;
/// Capitals and figures.
const LETTERS: i32 = 9;
const LETTERS_BIG: i32 = 18;
/// So far a finger goes before it turns the sky.
const DRAGS: i32 = 4;

thread_local! {
    /// 0 sky, 1 organ, 2 hive, 3 chart, 4 trails, 5 suns, 6 meteors.
    static LOOK: Cell<usize> = const { Cell::new(0) };
    /// How the sky turns: 0 soft, 1 the stars stand still, 2 as it was first.
    static WAY: Cell<usize> = const { Cell::new(0) };
    /// How the skills of rivals are shown: 0 lines beside the own, 1 marks on the skills, 2 through their eyes.
    static RIVALS: Cell<usize> = const { Cell::new(0) };
    /// The sign of the key that leads here.
    static SIGN: Cell<usize> = const { Cell::new(0) };
    static ASKED: Cell<bool> = const { Cell::new(false) };
}

/// Another version, and the screen opens if it is not there.
pub(crate) fn sketch(look: usize) {
    LOOK.set(look.min(6));
    ASKED.set(true);
}

/// A switch of the sketch. The first opens the screen, the second is seen in the match.
pub(crate) fn switch(what: usize, value: usize) {
    match what {
        0 => {
            RIVALS.set(value);
            ASKED.set(true);
        }
        _ => SIGN.set(value % SIGNS.len()),
    }
}

const SIGNS: [&str; 3] = ["skills-branch", "skills-orbit", "skills-meteor"];

pub(crate) fn sign() -> &'static str {
    SIGNS[SIGN.get()]
}

/// Whether the screen was asked for from outside, once.
pub(crate) fn asked() -> bool {
    ASKED.replace(false)
}

/// So many skills each chain has: rank, energy, ore, towers, ways, care, trade.
const CHAINS: [usize; 7] = [2, 3, 3, 3, 3, 3, 3];
const ALL: usize = 20;

struct Node {
    chain: usize,
    tier: usize,
    what: What,
}

enum What {
    Known(Skill),
    /// Name, sign and line. The signs are stand-ins.
    New(&'static str, &'static str, &'static str),
}

const fn node(chain: usize, tier: usize, what: What) -> Node {
    Node { chain, tier, what }
}

/// Chain by chain, each from its first skill on.
const NODES: [Node; ALL] = [
    node(0, 0, What::Known(Skill::Rank2)),
    node(0, 1, What::Known(Skill::Rank3)),
    node(1, 0, What::Known(Skill::Panels)),
    node(1, 1, What::Known(Skill::Crossing)),
    node(1, 2, What::Known(Skill::Again)),
    node(2, 0, What::Known(Skill::Drill)),
    node(2, 1, What::Known(Skill::Harvest)),
    node(2, 2, What::Known(Skill::Deep)),
    node(3, 0, What::Known(Skill::Tower)),
    node(3, 1, What::Known(Skill::High)),
    node(3, 2, What::New("Gate", "map", "A unit walks from one own tower to another in one move.")),
    node(4, 0, What::New("Long walk", "next", "Units walk 6 tiles through own land, not 4.")),
    node(4, 1, What::New("Ram", "end", "Rank 2 walks into towers.")),
    node(4, 2, What::New("Landing", "win", "A unit bought onto new land can still move.")),
    node(5, 0, What::New("Bright panels", "free", "Panels give 3 energy, not 2.")),
    node(5, 1, What::New("Ember", "again", "A unit without energy lasts one turn more.")),
    node(5, 2, What::New("Gardener", "privacy", "No spires grow on your land.")),
    node(6, 0, What::New("Salvage", "trophy", "Each drill, panels or tower you take pays 2 ore.")),
    node(6, 1, What::New("Barter", "motion", "4 energy become 1 ore.")),
    node(6, 2, What::New("Call-up", "talk", "A unit never costs more than 4 ore.")),
];

impl Node {
    fn skill(&self) -> Option<Skill> {
        if let What::Known(skill) = self.what { Some(skill) } else { None }
    }

    fn name(&self) -> &'static str {
        match self.what {
            What::Known(skill) => name(skill).text,
            What::New(name, ..) => name,
        }
    }

    fn sign(&self) -> &'static str {
        match self.what {
            What::Known(skill) => drawing(skill),
            What::New(_, sign, _) => sign,
        }
    }

    fn line(&self) -> &'static str {
        match self.what {
            What::Known(skill) => line(skill),
            What::New(.., line) => line,
        }
    }
}

fn before(id: usize) -> Option<usize> {
    (NODES[id].tier > 0).then(|| id - 1)
}

/// The skills of a chain.
fn chain(chain: usize) -> std::ops::Range<usize> {
    let first = CHAINS[..chain].iter().sum();
    first..first + CHAINS[chain]
}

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
    }
}

/// The ten new ones: what was found and what is learnt, for they are not in the match.
#[derive(Clone, Copy, Default)]
struct Own {
    found: [bool; ALL],
    learnt: [bool; ALL],
    /// For each side which of them it has. Made up: rivals cannot learn them yet.
    rivals: [[bool; ALL]; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Learnt,
    Open,
    /// The ore that is there is not enough.
    Dear(i32),
    /// This one comes first.
    Closed(usize),
    /// No planet has given it yet.
    Missing,
}

impl Own {
    fn has(&self, game: &Match, id: usize) -> bool {
        NODES[id].skill().map_or(self.learnt[id], |skill| has(game, skill))
    }

    fn price(game: &Match, id: usize) -> i32 {
        let more = game.state().learnt[PLAYER as usize].len() as i32;
        NODES[id].skill().map_or(4 * (NODES[id].tier as i32 + 1) + more, |skill| price(game, skill))
    }

    fn state(&self, game: &Match, id: usize) -> State {
        let ore = payer(game).map_or(0, |(_, ore)| ore);
        let found = NODES[id].skill().map_or(self.found[id], |skill| found(game).contains(&skill));
        match before(id) {
            _ if self.has(game, id) => State::Learnt,
            _ if !found => State::Missing,
            Some(before) if !self.has(game, before) => State::Closed(before),
            _ if ore < Self::price(game, id) => State::Dear(ore),
            _ => State::Open,
        }
    }

    /// Who else has it.
    fn rivals(&self, game: &Match, id: usize) -> Vec<Side> {
        others(game).into_iter().filter(|side| self.knows(game, *side, id)).collect()
    }

    fn knows(&self, game: &Match, side: Side, id: usize) -> bool {
        let learnt = &game.state().learnt[side as usize];
        NODES[id].skill().map_or(self.rivals[side as usize][id], |skill| learnt.contains(&skill))
    }

    fn states(&self, game: &Match) -> [State; ALL] {
        std::array::from_fn(|id| self.state(game, id))
    }
}

/// Why it cannot be learnt now.
fn why(state: State, id: usize) -> Option<String> {
    match state {
        State::Learnt | State::Open => None,
        State::Dear(ore) => Some(word!("skill.you-have", ore = ore)),
        State::Closed(before) => Some(closed(before)),
        State::Missing => Some(missing(id)),
    }
}

fn closed(before: usize) -> String {
    word!("skill.learn-first", skill = NODES[before].name())
}

fn missing(id: usize) -> String {
    let word = NODES[id].skill().map(|skill| skill.to_string());
    let gives = planets().iter().find(|planet| word.is_some() && planet.gives == word);
    gives.map_or("Not found yet.".into(), |gives| word!("skill.win-planet", planet = story::planet(gives.id)))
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
    Tile(usize),
    Back,
    Learn,
    /// Looks at the skills of the next rival, after the last one at the own.
    Eyes,
}

/// A skill on the screen.
struct Spot {
    at: [i32; 2],
    radius: i32,
    label: Option<Label>,
    /// Where a finger hits it.
    place: column::Place,
}

/// Its name beside it, in two rows where the room asks for it.
struct Label {
    x: i32,
    y: i32,
    room: i32,
}

/// The planet: its middle and its radius.
struct Ground {
    at: [i32; 2],
    radius: i32,
}

struct Layout {
    spots: [Spot; ALL],
    /// Where the star falls.
    planet: [i32; 2],
    ground: Ground,
    /// Organ: the foot of each column. Hive: the free cells, then that of the ore.
    cells: Vec<[i32; 2]>,
    /// The names of chains, where they stand, and whether the chain is in hand.
    words: Vec<(&'static str, [i32; 2], bool)>,
}

/// What stands around the skills.
struct Plan {
    /// Left, top, width and height of the room for them.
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
    /// Opposite of Back.
    eyes: column::Place,
}

impl Plan {
    fn new(zones: &Zones) -> Self {
        let Zones { width, height, upright, .. } = *zones;
        let main = places(zones, Main::Outside(3), Row::None, &Told::default()).main;
        let (back, eyes, learn) = (main[0], main[1], main[2]);
        if !upright {
            let (aside, lower) = ((width - 484).max(0) / 3, (height - 300).max(0) / 2);
            let left = 252 + aside;
            let beside = learn[0] - 2 - left;
            let is_free = beside >= 110;
            let wide = if is_free { beside } else { width - 10 - left }.min(130);
            return Self {
                field: [4, 28, left - 12, height - 34 - zones.bottom],
                plate: [left, 34 + lower, wide],
                floor: if is_free { height - 8.max(zones.bottom) } else { back[1] - 4 },
                scene: [wide - 2 * FRAME, 92],
                upright,
                head: 8,
                back,
                learn,
                eyes,
            };
        }
        let side = ((width - 340) / 2).max(12);
        let head = zones.top + 6;
        let mut plan = Self {
            field: [0, head + LETTERS_BIG + 2, width, 0],
            plate: [side, 0, width - 2 * side],
            floor: learn[1] - 4,
            scene: if zones.low() { [68, 64] } else { [96, 76] },
            upright,
            head,
            back,
            learn,
            eyes,
        };
        // Nothing moves, whatever is learnt: the plate has room for the longest words.
        let most = |id: usize| {
            let ends = [before(id).map(closed), Some(missing(id))].into_iter().flatten();
            let ends = ends.map(|words| text::rows(&words, plan.room())).max().unwrap_or(0);
            plan.tall(text::rows(NODES[id].line(), plan.room()) + ends.max(2) + 1)
        };
        let most = (0..ALL).map(most).max().unwrap_or(0);
        let free = (plan.floor - most - 6 - plan.field[1] - 330).max(0);
        plan.field[1] += free / 3;
        plan.plate[1] = plan.floor - most - free / 3;
        plan.field[3] = plan.plate[1] - 6 - plan.field[1];
        plan
    }

    /// How wide the words on the plate can be.
    fn room(&self) -> i32 {
        let beside = if self.upright { self.scene[0] + FRAME } else { 0 };
        self.plate[2] - beside - 2 * plate::FREE
    }

    /// How high the plate is with so many rows below the name.
    fn tall(&self, rows: i32) -> i32 {
        let words = LETTERS + rows * text::line_height(false) + 2 * plate::FREE;
        let [_, scene] = self.scene;
        if self.upright { words.max(scene + 2 * FRAME) } else { words + scene + FRAME }
    }

    /// The plate of a skill, and the scene that plays in it.
    fn plate(&self, id: usize, state: State, rivals: bool) -> [column::Place; 2] {
        let row = |words: &str| text::rows(words, self.room());
        let rows = row(NODES[id].line())
            + ending(state, id).map_or(0, |words| row(&words))
            + i32::from(has_price(state))
            + i32::from(rivals);
        let ([x, y, wide], high, [scene, tall]) = (self.plate, self.tall(rows), self.scene);
        let y = y.min(self.floor - high);
        let tall = if self.upright { high - 2 * FRAME } else { tall };
        [[x, y, wide, high], [x + FRAME, y + FRAME, scene, tall]]
    }
}

/// Something is learnt just now.
struct Moment {
    id: usize,
    ms: f64,
    /// What was seen before, and the ore.
    was: [State; ALL],
    ore: (i32, i32),
    /// The next one is dearer at once: the plate keeps what was paid.
    price: i32,
}

/// The finger that is down.
struct Held {
    finger: u32,
    /// What it touched, and whether it is still there.
    part: Option<Part>,
    on: bool,
    at: [i32; 2],
    /// It turns the sky.
    drags: bool,
}

/// The tree as it moves, and the finger on it. The default is not on the screen.
#[derive(Default)]
pub(crate) struct Tree {
    /// The skill in hand, as long as there is a tree.
    hand: Option<usize>,
    own: Own,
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
    /// The version that was drawn last.
    look: usize,
    /// Sky: the angle in front, and how fast it goes, in radians a second.
    turn: f64,
    spin: f64,
    /// On its way to the chain in hand, and whether a finger has just let it go.
    goes: Option<Goes>,
    dropped: bool,
    /// How much of a trail the stars have, below 0 the other way.
    glow: f64,
    /// Milliseconds since the chains have changed places at once.
    swapped: Option<f64>,
    /// How far the planet has flown: 0 as in the match, 1 far away.
    flight: f64,
    /// Where it was in the match, and the room it was given last.
    near: Option<([f64; 3], f64)>,
    /// The planet on its way: its middle and its air.
    disc: [f64; 3],
    /// The room that the planet got last.
    given: Option<Room>,
    /// The same, as long as it is a ball.
    last: Option<Room>,
    /// Which tiles were seen where when it left, from -1 to 1 right and up: so the ball lies as the planet did.
    seen: Vec<([f64; 2], TileId)>,
    /// Whose skills are looked at, if not the own.
    eyes: Option<Side>,
    /// How many of each chain are learnt.
    learnt: [usize; CHAINS.len()],
    /// Organ: how much of the room for names each chain has.
    wide: [f64; CHAINS.len()],
    /// The planet with this radius.
    ball: Option<(i32, Vec<ball::Spot>)>,
    /// To be heard now.
    pub sounds: Vec<Sound>,
    moves: bool,
}

/// From one chain to another: at first slowly, at last slowly.
struct Goes {
    chain: usize,
    from: f64,
    by: f64,
    seconds: f64,
    long: f64,
}

fn way() -> usize {
    WAY.get()
}

fn look() -> usize {
    LOOK.get()
}

impl Tree {
    /// Nothing happens where nothing can be learnt.
    pub fn open(&mut self, game: &Match) {
        let own = self.own;
        let states = own.states(game);
        let of = |wanted: fn(&State) -> bool| states.iter().position(wanted);
        let hand = of(|state| *state == State::Open).or(of(|state| matches!(state, State::Dear(_))));
        let hand = hand.or(of(|state| *state == State::Learnt)).filter(|_| !found(game).is_empty());
        let flown = std::mem::take(self);
        *self = Self::with(hand, own).goes_on(flown);
    }

    fn with(hand: Option<usize>, own: Own) -> Self {
        let chain = hand.map_or(0, |id| NODES[id].chain);
        let mut tree = Self { hand, own, turn: chain as f64 * sky::APART, ..Self::default() };
        tree.wide[chain] = 1.0;
        tree
    }

    /// What is learnt of the new ones stays.
    pub fn close(&mut self) {
        let flown = std::mem::take(self);
        *self = Self::with(None, flown.own).goes_on(flown);
    }

    /// It answers, and the screen is its own.
    pub fn is_open(&self) -> bool {
        self.hand.is_some()
    }

    /// The flight is that of the one before.
    fn goes_on(self, Self { flight, near, disc, given, last, seen, ball, .. }: Self) -> Self {
        Self { flight, near, disc, given, last, seen, ball, ..self }
    }

    /// The planet is so small that only the colours of its land are left of it.
    pub fn is_ball(&self) -> bool {
        self.is_far() && self.last.is_some()
    }

    /// The planet is not where the match has it.
    pub fn is_far(&self) -> bool {
        look() == 4 && self.flight > 0.0
    }

    /// Ends the flight at once.
    pub fn hurry(&mut self) {
        self.flight = f64::from(u8::from(self.is_open()));
        self.ms = self.ms.max(CAME);
        self.moves = true;
    }

    /// The room of the planet on its way: it shrinks evenly to the eye, until it is as small as the trails need it.
    pub fn room(&mut self, mut room: Room, stage: Option<&Stage>, zones: &Zones) -> Room {
        let before = self.given.unwrap_or(room);
        let circle = stage.and_then(Stage::circle).map(|[x, y, wide]| [x, y, wide - bar::FAR]);
        let (Some([x, y, now]), true) = (circle, self.is_far()) else {
            (self.near, self.last, self.given) = (None, None, None);
            return room;
        };
        let frame = &mut room.frame;
        let side = (frame.width as f64).min(frame.height as f64 - frame.above - frame.below);
        if self.near.is_none() {
            self.look_at(stage, [x, y, now]);
        }
        let (from, last) = self.near.unwrap_or(([x, y, now], side));
        let Ground { at, radius } = still::trails(Plan::new(zones).field).ground;
        let (part, far) = (smooth(self.flight), f64::from(radius) + AIR);
        let wide = from[2].powf(1.0 - part) * far.powf(part);
        let gone = (from[2] - wide) / (from[2] - far).max(1.0);
        let middle = [0, 1].map(|k| from[k] + (f64::from(at[k]) - from[k]) * gone);
        self.disc = [middle[0], middle[1], wide];
        if wide < far * BALL {
            self.near = Some((from, last));
            // Nothing of it has to be painted any more.
            return *self.last.get_or_insert(before);
        }
        self.last = None;
        // How large it comes out is seen from the last picture.
        let off = wide / now;
        let side = if self.flight >= 1.0 && (off - 1.0).abs() < 0.04 { last } else { (last * off).max(16.0) };
        self.near = Some((from, side));
        room.x = (middle[0] - frame.width as f64 / 2.0).round() as i32;
        frame.above = (middle[1] - side / 2.0).round();
        frame.below = frame.height as f64 - frame.above - side.round();
        self.given = Some(room);
        room
    }

    /// Remembers which tiles are seen where.
    fn look_at(&mut self, stage: Option<&Stage>, [x, y, wide]: [f64; 3]) {
        let spots = (-6..=6).flat_map(|v| (-6..=6).map(move |u| [f64::from(u) / 8.0, f64::from(v) / 8.0]));
        let tile = |[u, v]: [f64; 2]| {
            let at = [(x + u * wide) as i32, (y - v * wide) as i32];
            Some(([u, v], stage?.under(at)?.tile?))
        };
        self.seen = spots.filter(|[u, v]| u.hypot(*v) < 0.78).filter_map(tile).collect();
        self.ball = None;
    }

    /// Right, up and the middle of what was seen, as the tiles of the rules lie.
    fn view(&self, game: &Match, ground: &Ball) -> [Vec3; 3] {
        let mut sums = [Vec3::new(0.0, 0.0, 0.0); 3];
        for ([u, v], id) in &self.seen {
            let (at, deep) = (ground.up(*id), (1.0 - u * u - v * v).sqrt());
            for (sum, part) in sums.iter_mut().zip([*u, *v, deep]) {
                let part = part as f32;
                *sum = Vec3::new(sum.x + at.x * part, sum.y + at.y * part, sum.z + at.z * part);
            }
        }
        if self.seen.len() < 20 {
            return ball::opens(game.state(), ground);
        }
        let middle = sums[2].unit();
        let up = sums[1].along(middle).unit();
        [up.cross(middle), up, middle]
    }

    /// Night spreads from the planet, and the trails of the stars are in it.
    pub fn night(&self, picture: &mut Picture, stage: &Stage, zones: &Zones) {
        let ([x, y, wide], ball) = (self.disc, self.is_ball());
        let mut night = Picture::new(picture.width, picture.height, Tone::Night);
        let Ground { at, radius } = still::trails(Plan::new(zones).field).ground;
        still::night(&mut night, at, radius);
        let part = smooth((self.flight * 1.5).min(1.0));
        let dusk = wide + part * (picture.width + picture.height) as f64;
        for (i, tone) in picture.tones.iter_mut().enumerate() {
            let [u, v] = [i % night.width, i / night.width];
            let far = (u as f64 - x).hypot(v as f64 - y);
            if far < dusk && (ball || stage.is_sky([u as i32, v as i32])) {
                *tone = night.tones[i];
            }
        }
        if part > 0.5 {
            picture.sky = Tone::Night;
        }
        if let Some((_, spots)) = self.ball.as_ref().filter(|_| ball) {
            ball::draw(picture, spots, [x.round() as i32, y.round() as i32]);
        }
    }

    /// Milliseconds since something came that comes `late`: the trails run out from the planet.
    fn came(&self, late: f64) -> f64 {
        if look() != 4 || self.still { f64::INFINITY } else { self.ms - late }
    }

    /// The same for a skill: it comes as its trail is there.
    fn comes(&self, id: usize) -> f64 {
        self.came(RUNS + 60.0 + 45.0 * NODES[id].chain as f64 + 70.0 * NODES[id].tier as f64)
    }

    fn layout(&self, plan: &Plan) -> Layout {
        match look() {
            0 => sky::layout(plan.field, self.turn),
            1 => organ::layout(plan.field, &self.wide),
            2 => hive::layout(plan.field),
            3 => still::chart(plan.field, self.chain()),
            4 => still::trails(plan.field),
            5 => still::suns(plan.field, self.chain()),
            _ => {
                let falls = self.moment.as_ref().map(|moment| {
                    let up = ((moment.ms - OPENS) / 220.0).clamp(0.0, 1.0);
                    (moment.id, (moment.ms / HITS).clamp(0.0, 1.0).powf(1.6), up)
                });
                still::meteors(plan.field, &self.learnt, falls)
            }
        }
    }

    fn chain(&self) -> usize {
        self.hand.map_or(0, |id| NODES[id].chain)
    }

    /// What is seen of each skill: while the star falls that of before.
    fn states(&self, game: &Match) -> [State; ALL] {
        let Some(side) = self.eyes else { return self.mine(game) };
        std::array::from_fn(
            |id| if self.own.knows(game, side, id) { State::Learnt } else { State::Closed(id) },
        )
    }

    /// The same of the own ones: the plate always speaks of the player.
    fn mine(&self, game: &Match) -> [State; ALL] {
        let mut states = self.own.states(game);
        if let Some(Moment { id, ms, was, .. }) = &self.moment {
            for (at, state) in states.iter_mut().enumerate() {
                if *ms < if at == *id { TURNS } else { OPENS } {
                    *state = was[at];
                }
            }
        }
        states
    }

    /// Goes on by some seconds. True if there is something new to draw.
    pub fn step(&mut self, game: &Match, zones: &Zones, seconds: f64, still: bool) -> bool {
        let far = self.is_far();
        let goes = if still { 1.0 } else { seconds / if self.is_open() { FLIES } else { RETURNS } };
        if look() == 4 {
            self.flight = (self.flight + if self.is_open() { goes } else { -goes }).clamp(0.0, 1.0);
        }
        if self.is_ball() {
            let radius = (self.disc[2] - AIR).round() as i32;
            if self.ball.as_ref().is_none_or(|(of, _)| *of != radius) {
                let ground = Ball::new(game.state().n);
                let view = self.view(game, &ground);
                self.ball = Some((radius, ground.spots(game.state(), view, radius)));
            }
        }
        let Some(id) = self.hand else { return far };
        let ms = seconds * 1000.0;
        self.ms += ms;
        self.still = still;
        self.shaken = self.shaken.map(|before| before + ms).filter(|ms| *ms < 240.0);
        if let Some(moment) = &mut self.moment {
            let before = moment.ms;
            moment.ms = if still { ENDS } else { before + ms };
            let now = moment.ms;
            let passed = |at: f64| before < at && now >= at;
            self.sounds.extend(passed(HITS).then_some(Sound::Build));
            self.sounds.extend(passed(TURNS).then_some(Sound::Rank));
        }
        self.moment = self.moment.take().filter(|moment| moment.ms < ENDS);

        let has = |id: &usize| self.own.has(game, *id);
        self.learnt = std::array::from_fn(|at| chain(at).filter(has).count());

        let chain = NODES[id].chain;
        let dragged = self.held.as_ref().is_some_and(|held| held.drags);
        if !dragged {
            let away = (chain as f64 * sky::APART - self.turn + std::f64::consts::PI)
                .rem_euclid(std::f64::consts::TAU)
                - std::f64::consts::PI;
            if way() == 2 {
                let part = if still || away.abs() < 0.004 { 1.0 } else { 1.0 - (-seconds * 8.0).exp() };
                self.turn += away * part;
                self.spin = if still || seconds <= 0.0 { 0.0 } else { away * part / seconds };
            } else {
                self.turns(chain, away, seconds, still);
            }
        } else if way() != 2 {
            // A finger that rests lets the stars rest.
            self.spin *= (-seconds * 12.0).exp();
        }
        let wanted = if self.spin.abs() < 0.3 { 0.0 } else { self.spin.signum() };
        let away = wanted - self.glow;
        self.glow += away.clamp(-seconds * 3.5, seconds * 3.5);
        if still {
            self.glow = 0.0;
        }
        self.swapped = self.swapped.map(|before| before + ms).filter(|ms| *ms < motion::FLAP);
        let mut widens = false;
        for (at, wide) in self.wide.iter_mut().enumerate() {
            let away = f64::from(u8::from(at == chain)) - *wide;
            widens |= away != 0.0;
            *wide += if still || away.abs() < 0.008 { away } else { away * (1.0 - (-seconds * 16.0).exp()) };
        }

        let states = self.states(game);
        let learns = states[id] == State::Open && self.moment.is_none();
        self.flaps.turn(self.ms, still, [true, learns]);
        let moves = self.flaps.moves(self.ms)
            || self.shaken.is_some()
            || self.moment.is_some()
            || dragged
            || self.spin != 0.0
            || look() == 4 && (self.flight < 1.0 || self.ms < CAME)
            || self.glow != 0.0
            || self.swapped.is_some()
            || widens
            || std::mem::replace(&mut self.look, look()) != look();
        let plan = Plan::new(zones);
        let skill = NODES[id].skill();
        if self.shown.as_ref().map(|(of, _)| *of) != skill {
            self.shown = skill.map(|skill| (skill, Shown::skill(skill)));
        }
        let [_, place] = plan.plate(id, self.mine(game)[id], !self.about(game, id).0.is_empty());
        let shown = self.shown.as_mut().is_some_and(|(_, shown)| shown.step(seconds, place, still));
        let radius = self.layout(&plan).ground.radius;
        if look() != 4 && self.ball.as_ref().is_none_or(|(of, _)| *of != radius) {
            self.ball = Some((radius, planet(game, radius)));
        }
        let fresh = shown || moves || self.moves;
        self.moves = moves;
        fresh
    }

    /// The sky goes to the chain in hand: softly, or the chains change places at once.
    fn turns(&mut self, chain: usize, away: f64, seconds: f64, still: bool) {
        self.spin = 0.0;
        if away.abs() < 1e-6 {
            (self.goes, self.dropped) = (None, false);
            return;
        }
        if still || way() == 1 && !self.dropped {
            self.turn += away;
            (self.goes, self.glow) = (None, away.signum());
            self.swapped = Some(0.0);
            return;
        }
        if self.goes.as_ref().is_none_or(|goes| goes.chain != chain) {
            let long = 0.3 + 0.13 * away.abs() / sky::APART;
            self.goes = Some(Goes { chain, from: self.turn, by: away, seconds: 0.0, long });
        }
        let Some(goes) = &mut self.goes else { return };
        goes.seconds += seconds;
        let part = (goes.seconds / goes.long).min(1.0);
        self.turn = goes.from + goes.by * part * part * (3.0 - 2.0 * part);
        self.spin = goes.by * 6.0 * part * (1.0 - part) / goes.long;
    }

    /// Seconds until there is something new. None: it stands still.
    pub fn next(&self) -> Option<f64> {
        let shown = || self.shown.as_ref().and_then(|(_, shown)| shown.next());
        if self.hand.is_none() && self.is_far() {
            return Some(1.0 / 60.0);
        }
        self.hand.and_then(|_| if self.moves { Some(1.0 / 60.0) } else { shown() })
    }

    fn part(&self, game: &Match, zones: &Zones, (x, y): (i32, i32)) -> Option<Part> {
        let on = |[left, top, width, height]: column::Place| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        let plan = Plan::new(zones);
        let key = self.keys(game, &plan).into_iter().find(|(_, place)| on(*place)).map(|(part, _)| part);
        key.or_else(|| {
            let layout = self.layout(&plan);
            let far = |id: &usize| {
                let [u, v] = layout.spots[*id].at;
                (u - x).pow(2) + (v - y).pow(2)
            };
            (0..ALL).filter(|id| on(layout.spots[*id].place)).min_by_key(far).map(Part::Tile)
        })
    }

    /// The keys that can be tapped, and where.
    fn keys(&self, game: &Match, plan: &Plan) -> Vec<(Part, column::Place)> {
        let place = |part| match part {
            Part::Learn => plan.learn,
            Part::Eyes => plan.eyes,
            _ => plan.back,
        };
        self.parts(game).into_iter().map(|part| (part, place(part))).collect()
    }

    fn parts(&self, game: &Match) -> Vec<Part> {
        let can = |id| self.moment.is_none() && self.own.state(game, id) == State::Open;
        let learns = self.eyes.is_none() && self.hand.is_some_and(can);
        let looks = RIVALS.get() == 2 && look() == 4 && !others(game).is_empty();
        let parts = [(Part::Back, true), (Part::Learn, learns), (Part::Eyes, looks)];
        parts.into_iter().filter(|(_, is)| *is).map(|(part, _)| part).collect()
    }

    /// Whose skills the next tap shows. None: the own.
    fn next_eyes(&self, game: &Match) -> Option<Side> {
        let others = others(game);
        let now = self.eyes.and_then(|side| others.iter().position(|other| *other == side));
        others.get(now.map_or(0, |now| now + 1)).copied()
    }

    fn look_on(&mut self, game: &Match) -> Touched {
        self.eyes = self.next_eyes(game);
        (self.swapped, self.moment, self.moves) = (Some(0.0), None, true);
        Touched::Chose
    }

    /// Nothing goes past it: the planet is away.
    pub fn touch(&mut self, game: &Match, zones: &Zones, input: Input) -> Touched {
        match input {
            Input::Press { id, x, y } if self.held.is_none() => {
                self.over = None;
                self.moves = true;
                // A tap ends the flight.
                if look() == 4 && !self.still && self.ms < STANDS {
                    self.hurry();
                    return Touched::Held;
                }
                // A tap ends the moment, and does nothing else.
                if let Some(moment) = &mut self.moment {
                    if moment.ms < HITS {
                        self.sounds.push(Sound::Build);
                    }
                    self.moment = None;
                    return Touched::Held;
                }
                let (x, y) = zones.pixel(x, y);
                let part = self.part(game, zones, (x, y));
                if part == Some(Part::Learn) && self.ms < WAITS {
                    return Touched::Held;
                }
                self.held = Some(Held { finger: id, part, on: true, at: [x, y], drags: false });
                match part {
                    Some(Part::Tile(skill)) if look() == 5 && NODES[skill].chain != self.chain() => {
                        self.front(game, NODES[skill].chain)
                    }
                    Some(Part::Tile(skill)) if look() > 0 => self.take(skill),
                    _ => Touched::Held,
                }
            }
            Input::Move { id, x, y } => {
                let (x, y) = zones.pixel(x, y);
                let under = self.part(game, zones, (x, y));
                let Some(held) = self.held.as_mut().filter(|held| held.finger == id) else {
                    return Touched::Held;
                };
                self.moves = true;
                held.on = under == held.part;
                let is_key = matches!(held.part, Some(Part::Back | Part::Learn | Part::Eyes));
                if look() == 0 && !is_key {
                    let plan = Plan::new(zones);
                    let [_, top, _, height] = plan.field;
                    let [u, v] = held.at;
                    let inside = v < top + height || !plan.upright;
                    if held.drags || inside && (x - u).abs().max((y - v).abs()) >= DRAGS {
                        let middle = sky::layout(plan.field, self.turn).planet;
                        let gone = sky::angle(middle, [x, y]) - sky::angle(middle, [u, v]);
                        let pi = std::f64::consts::PI;
                        let gone = (gone + pi).rem_euclid(2.0 * pi) - pi;
                        // The middle has no angle: there a finger would throw the sky around.
                        self.turn -= gone.clamp(-0.5, 0.5);
                        self.spin = -gone.clamp(-0.5, 0.5) * 60.0;
                        (held.at, held.drags) = ([x, y], true);
                        self.goes = None;
                    }
                    return Touched::Held;
                }
                // A finger that glides over the others takes them up.
                match (held.part, under) {
                    (Some(Part::Tile(_)), Some(Part::Tile(skill))) if look() != 5 => {
                        (held.part, held.on) = (under, true);
                        self.take(skill)
                    }
                    _ => Touched::Held,
                }
            }
            Input::Release { id, x, y } => {
                let under = self.part(game, zones, zones.pixel(x, y));
                let Some(held) = self.held.take_if(|held| held.finger == id) else { return Touched::Held };
                self.moves = true;
                if held.drags {
                    return self.comes_to_rest(game);
                }
                match held.part.filter(|part| Some(*part) == under) {
                    Some(Part::Back) => Touched::Back,
                    Some(Part::Learn) => self.learn(game),
                    Some(Part::Eyes) => self.look_on(game),
                    Some(Part::Tile(skill)) if look() != 5 => self.take(skill),
                    Some(Part::Tile(_)) | None => Touched::Held,
                }
            }
            Input::Cancel { id } => {
                self.moves |= self.held.take_if(|held| held.finger == id).is_some();
                Touched::Held
            }
            Input::Hover { x, y } => {
                let over = self.part(game, zones, zones.pixel(x, y));
                self.moves |= over != self.over;
                self.over = over;
                Touched::Held
            }
            Input::Wheel { notches, .. } => {
                let (many, at) = (CHAINS.len(), self.hand.map_or(0, |id| NODES[id].chain));
                let to = if notches < 0.0 { at + 1 } else { at + many - 1 } % many;
                self.front(game, to)
            }
            _ => Touched::Held,
        }
    }

    /// The sky was let go: the nearest chain comes to the front.
    fn comes_to_rest(&mut self, game: &Match) -> Touched {
        self.dropped = true;
        let throws = if way() == 2 { self.spin * 0.05 } else { 0.0 };
        let to = ((self.turn + throws) / sky::APART).round() as i64;
        self.front(game, to.rem_euclid(CHAINS.len() as i64) as usize)
    }

    /// The chain comes to the front with its next skill in hand.
    fn front(&mut self, game: &Match, to: usize) -> Touched {
        if self.hand.is_some_and(|id| NODES[id].chain == to) {
            return Touched::Held;
        }
        let next = chain(to).find(|id| !self.own.has(game, *id));
        self.take(next.unwrap_or(chain(to).end - 1))
    }

    fn take(&mut self, id: usize) -> Touched {
        if self.hand == Some(id) {
            return Touched::Held;
        }
        if look() == 5 && NODES[id].chain != self.chain() {
            self.swapped = Some(0.0);
        }
        (self.hand, self.moment, self.shaken, self.moves) = (Some(id), None, None, true);
        Touched::Chose
    }

    /// Learns the one in hand.
    pub fn learn(&mut self, game: &Match) -> Touched {
        let (Some(id), Some((base, ore))) = (self.hand, payer(game)) else { return Touched::Held };
        if self.moment.take().is_some() {
            return Touched::Held;
        }
        match self.own.state(game, id) {
            State::Learnt => Touched::Held,
            State::Open => {
                let (was, price) = (self.own.states(game), Own::price(game, id));
                self.sounds.push(Sound::Claim(4));
                self.moves = true;
                match NODES[id].skill() {
                    Some(skill) => {
                        let ore = (ore, ore - price);
                        self.moment = Some(Moment { id, ms: 0.0, was, ore, price });
                        Touched::Learn(Command::Learn(base, skill))
                    }
                    None => {
                        self.own.learnt[id] = true;
                        self.moment = Some(Moment { id, ms: 0.0, was, ore: (ore, ore), price });
                        Touched::Held
                    }
                }
            }
            _ => {
                self.shaken = Some(0.0);
                Touched::Refused
            }
        }
    }

    /// The next one comes into hand, after the last the first.
    pub fn next_skill(&mut self) -> Touched {
        self.take(self.hand.map_or(0, |id| (id + 1) % ALL))
    }

    /// An arrow: the skill beside, above or below the one in hand.
    pub fn go(&mut self, key: Key) -> Touched {
        let Some(hand) = self.hand else { return Touched::Held };
        let Node { chain: at, tier, .. } = NODES[hand];
        let many = CHAINS.len();
        let beside = |to: usize| chain(to).start + tier.min(CHAINS[to] - 1);
        let to = match key {
            Key::Left => beside((at + many - 1) % many),
            Key::Right => beside((at + 1) % many),
            Key::Up => (hand + 1).min(chain(at).end - 1),
            _ => hand - usize::from(tier > 0),
        };
        self.take(to)
    }

    /// Presses a part by its number among the controls.
    pub fn press(&mut self, game: &Match, control: usize) -> Touched {
        if control < ALL {
            return self.take(control);
        }
        match self.parts(game).get(control - ALL) {
            Some(Part::Back) => Touched::Back,
            Some(Part::Learn) => self.learn(game),
            Some(Part::Eyes) => self.look_on(game),
            _ => Touched::Held,
        }
    }

    pub fn controls(&self, game: &Match, zones: &Zones) -> Vec<Control> {
        let plan = Plan::new(zones);
        let layout = self.layout(&plan);
        let tile = |id| Control { name: self.name(game, id), place: layout.spots[id].place, on: true };
        let key = |(part, place)| {
            let name = match part {
                Part::Learn => word!("key.learn"),
                Part::Eyes => self.next_eyes(game).map_or("You", called),
                _ => word!("key.back"),
            };
            Control { name: name.into(), place, on: true }
        };
        let keys = self.keys(game, &plan).into_iter().map(key);
        (0..ALL).map(tile).chain(keys).collect()
    }

    /// The one in hand, in words, and what stands on the plate.
    pub fn said(&self, game: &Match) -> String {
        let words = |id: usize| {
            let why = why(self.own.state(game, id), id).unwrap_or_default();
            words::said(&[self.name(game, id), words::sentences([NODES[id].line(), &why])])
        };
        self.hand.map_or(String::new(), words)
    }

    /// A skill in words: "Drill, 11 ore, can be learnt, blue has it".
    fn name(&self, game: &Match, id: usize) -> String {
        let state = self.own.state(game, id);
        let what = match state {
            State::Learnt => word!("said.learnt"),
            State::Open => word!("said.can-learn"),
            State::Dear(_) => word!("said.too-dear"),
            State::Closed(_) => word!("said.needs-before"),
            State::Missing => word!("said.not-found"),
        };
        let mut words = vec![NODES[id].name().to_owned()];
        if state != State::Learnt {
            words.push(word!("said.costs", ore = Own::price(game, id)));
        }
        words.push(what.into());
        let whose = |side| word!("said.has-it", side = controls::whose(side));
        words.extend(self.own.rivals(game, id).into_iter().map(whose));
        words::commas(&words)
    }

    pub fn draw(&self, picture: &mut Picture, game: &Match, zones: &Zones) {
        let Some(hand) = self.hand else { return };
        let (plan, states) = (Plan::new(zones), self.states(game));
        let layout = self.layout(&plan);
        let ms = if self.still { 0.0 } else { self.ms };
        if look() == 0 {
            let [_, _, width, height] = plan.field;
            let near = (f64::from(width.min(height)) * 0.62, way() == 0);
            if way() == 2 {
                sky::stars(picture, layout.planet, self.turn, self.spin * 0.035, ms / 1000.0);
            } else {
                sky::calm(picture, layout.planet, near, (self.turn, self.glow), ms / 1000.0);
            }
        } else if look() != 4 {
            draw_stars(picture, &Camera { at: [0.0; 2], zoom: 1.0 }, ms / 1000.0);
        }
        if let Some((_, spots)) = self.ball.as_ref().filter(|_| !matches!(look(), 4 | 5)) {
            // One so large goes down behind the plate in stripes.
            let [_, top, ..] = plan.field;
            let sinks = top + plan.field[3] - layout.ground.at[1];
            let is_there = |row: i32| {
                let (band, line) = ((row - sinks).div_euclid(6), (row - sinks).rem_euclid(6));
                band < 0 || line < 5 - band
            };
            if matches!(look(), 1 | 6) && plan.upright {
                let spots: Vec<_> = spots.iter().copied().filter(|(_, row, _)| is_there(*row)).collect();
                ball::draw(picture, &spots, layout.ground.at);
            } else {
                ball::draw(picture, spots, layout.ground.at);
            }
        }
        match look() {
            0 => self.draw_ways(picture, &layout, &states),
            1 => self.draw_pillars(picture, &layout, &states),
            2 => self.draw_field(picture, game, &layout),
            3 => self.draw_figures(picture, &layout, &states),
            4 => self.draw_trails(picture, game, &layout, &states),
            5 => self.draw_suns(picture, &layout, &states, ms / 1000.0),
            _ => self.draw_meteors(picture, &layout, &states),
        }
        if let Some(moment) = &self.moment {
            // What stands still has no light that runs over the whole screen.
            let far = if look() > 2 { 64.0 } else { f64::INFINITY };
            draw_ring(picture, self.target(&layout, moment.id), moment.ms - HITS, far);
        }
        for id in (0..ALL).filter(|id| *id != hand) {
            self.draw_skill(picture, &layout.spots[id], id, states[id]);
        }
        if look() == 2 {
            self.draw_doors(picture, &layout, &states);
        }
        self.draw_skill(picture, &layout.spots[hand], hand, states[hand]);
        if let Some(moment) = self.moment.as_ref().filter(|moment| look() != 6 || moment.ms >= HITS) {
            draw_falling(picture, self.target(&layout, moment.id), moment.ms);
        }
        for (name, [x, y], chosen) in &layout.words {
            text::line(picture, name, *x, *y, false, if *chosen { Tone::Snow } else { Tone::Glacier });
        }
        if self.came(STANDS) < 0.0 {
            return;
        }
        self.draw_head(picture, game, zones, &plan);
        let price = self.moment.as_ref().map_or_else(|| Own::price(game, hand), |moment| moment.price);
        self.draw_rivals(picture, game, &plan, &layout);
        let about = self.about(game, hand);
        draw_plate(picture, &about, &plan, hand, (self.mine(game)[hand], price));
        if let Some((_, shown)) = &self.shown {
            shown.draw(picture);
        }
        let touch = |part| match &self.held {
            Some(Held { part: Some(held), on: true, .. }) if *held == part => Touch::Pressed,
            None if self.over == Some(part) => Touch::Over,
            _ => Touch::None,
        };
        let key =
            |part, sign, word| Cap { sign, word, room: ALONE, touch: touch(part), ms, ..Cap::default() };
        key(Part::Back, "back", word!("key.back")).appear(picture, plan.back, self.flaps.ms(0, self.ms));
        if states[hand] == State::Open && self.moment.is_none() {
            let learn =
                Cap { form: Form::Star, state: Next::Next, ..key(Part::Learn, "", word!("key.learn")) };
            learn.appear(picture, plan.learn, self.flaps.ms(1, self.ms));
        }
    }

    /// Who of the rivals has it, and the words for it.
    fn about(&self, game: &Match, id: usize) -> (Vec<Side>, String) {
        let sides = self.own.rivals(game, id);
        let words =
            if let [side] = sides[..] { format!("{} has it.", called(side)) } else { "have it.".into() };
        (sides, words)
    }

    /// The skills of rivals: lines along the trails are behind the skills already, here are the marks on them, and the
    /// keys that look through their eyes.
    fn draw_rivals(&self, picture: &mut Picture, game: &Match, plan: &Plan, layout: &Layout) {
        if look() != 4 {
            return;
        }
        match RIVALS.get() {
            0 => {
                for (at, side) in
                    (0..CHAINS.len()).flat_map(|at| others(game).into_iter().map(move |side| (at, side)))
                {
                    let last = chain(at).rev().find(|id| self.own.knows(game, side, *id));
                    let last = last.filter(|id| self.comes(*id) >= 0.0);
                    let Some(Spot { at: [x, y], radius, .. }) = last.map(|id| &layout.spots[id]) else {
                        continue;
                    };
                    let row = others(game).iter().position(|other| *other == side).unwrap_or(0) as i32;
                    bar::stone(picture, [x + radius - 3, y - 9 + 10 * row, 7, 9], Some(side as u8));
                }
            }
            1 => {
                for (id, Spot { at: [x, y], radius, .. }) in layout.spots.iter().enumerate() {
                    if self.comes(id) < 0.0 {
                        continue;
                    }
                    for (row, side) in self.own.rivals(game, id).into_iter().enumerate() {
                        bar::stone(
                            picture,
                            [x + radius - 3, y - 9 + 10 * row as i32, 7, 9],
                            Some(side as u8),
                        );
                    }
                }
            }
            _ => {
                let next = self.next_eyes(game);
                let word = next.map_or("You", called);
                Cap { sign: "free", word, ..Cap::default() }.draw(picture, plan.eyes);
                let [x, y, wide, high] = plan.eyes;
                let middle = [x + wide / 2, y + (high - BELOW) / 2];
                shape::hexagon(picture, middle, (high - BELOW) / 2 - 2, [Tone::Shade; 2]);
                let side = next.unwrap_or(PLAYER);
                bar::stone(picture, [middle[0] - 7, middle[1] - 8, 14, 16], Some(side as u8));
            }
        }
    }

    /// Where the star falls for this skill.
    fn target(&self, layout: &Layout, id: usize) -> [i32; 2] {
        match look() {
            1 => layout.cells[NODES[id].chain],
            6 => layout.spots[id].at,
            _ => layout.planet,
        }
    }

    /// How much of the way to a skill is light.
    fn lit(&self, id: usize, state: State) -> f64 {
        match &self.moment {
            Some(moment) if moment.id == id => ((moment.ms - HITS) / (TURNS - HITS)).clamp(0.0, 1.0),
            _ => f64::from(u8::from(state == State::Learnt)),
        }
    }

    /// Sky: dots from the planet and from skill to skill, and light as far as is learnt.
    fn draw_ways(&self, picture: &mut Picture, layout: &Layout, states: &[State; ALL]) {
        for id in 0..ALL {
            let from = before(id).map_or(layout.planet, |before| layout.spots[before].at);
            let to = layout.spots[id].at;
            let skips = if before(id).is_some() { 0 } else { layout.ground.radius + 5 };
            let [x, y] = [0, 1].map(|k| f64::from(to[k] - from[k]));
            let long = x.hypot(y).max(1.0) as i32;
            let lit = (self.lit(id, states[id]) * f64::from(long)) as i32;
            for at in skips..long {
                let part = f64::from(at) / f64::from(long);
                let spot = [from[0] + (x * part).round() as i32, from[1] + (y * part).round() as i32];
                if at < lit {
                    picture.fill(spot[0], spot[1], 2, 2, Tone::Snow);
                } else if at % 4 == 0 {
                    picture.set(spot[0], spot[1], Tone::Glacier);
                }
            }
        }
    }

    /// Chart: lines from star to star.
    fn draw_figures(&self, picture: &mut Picture, layout: &Layout, states: &[State; ALL]) {
        for id in 0..ALL {
            let Some(before) = before(id) else { continue };
            let [from, to] = [before, id].map(|id| layout.spots[id].at);
            let [x, y] = [0, 1].map(|k| f64::from(to[k] - from[k]));
            let long = x.hypot(y).max(1.0) as i32;
            let lit = (self.lit(id, states[id]) * f64::from(long)) as i32;
            let chosen = NODES[id].chain == self.chain();
            for at in 0..long {
                let part = f64::from(at) / f64::from(long);
                let spot = [from[0] + (x * part).round() as i32, from[1] + (y * part).round() as i32];
                if at < lit {
                    picture.fill(spot[0], spot[1], 2, 2, Tone::Snow);
                } else if chosen || at % 4 == 0 {
                    picture.set(spot[0], spot[1], if chosen { Tone::Glacier } else { Tone::Shade });
                }
            }
        }
    }

    /// Trails: each star has run as far as its chain is learnt, and beside it those of the rivals.
    fn draw_trails(&self, picture: &mut Picture, game: &Match, layout: &Layout, states: &[State; ALL]) {
        let middle = layout.ground.at;
        for (at, [far, _]) in layout.cells.iter().enumerate() {
            let down = |id: usize| layout.spots[id].at[1] - middle[1];
            let ids = chain(at);
            let end = down(ids.end - 1);
            let first = down(ids.start) + 2 * layout.spots[ids.start].radius;
            // So much of it has come.
            let here = (self.came(RUNS + 45.0 * at as f64) / 300.0).clamp(0.0, 1.0);
            let most = first + (f64::from(end - first) * here) as i32;
            let chosen = at == self.chain();
            let rest = if chosen { Tone::Glacier } else { Tone::Shade };
            let way = |step: i32| (chosen || step % 4 < 2).then_some((1, rest));
            still::arc(picture, middle, *far, [first, most], way);
            if RIVALS.get() == 0 {
                for (row, side) in others(game).into_iter().enumerate() {
                    let last = ids.clone().rev().find(|id| self.own.knows(game, side, *id));
                    let Some(to) = last.map(|id| down(id).max(most)) else { continue };
                    let line = |_| Some((2, Tone::side(side as u8)));
                    still::arc(picture, middle, far + 4 + 3 * row as i32, [first, to], line);
                }
            }
            let tone = self.eyes.map_or(Tone::Snow, |side| Tone::side(side as u8));
            let mut from = first;
            for id in ids {
                let to = from + (f64::from(down(id) - from) * self.lit(id, states[id])) as i32;
                let begins = from == first;
                let light = |step: i32| if begins && step < 8 { (1, Tone::Glacier) } else { (3, tone) };
                let spot = [middle[0] - 1, middle[1] - 1];
                still::arc(picture, spot, *far, [from, to.max(most)], |step| Some(light(step)));
                from = down(id);
            }
        }
    }

    /// Suns: the one in hand with the ways of its skills, the others far away.
    fn draw_suns(&self, picture: &mut Picture, layout: &Layout, states: &[State; ALL], seconds: f64) {
        for (at, middle) in layout.cells.iter().enumerate() {
            let near = at == self.chain();
            for id in chain(at).filter(|_| near) {
                still::orbit(picture, *middle, layout.spots[id].at, states[id] == State::Learnt);
            }
            // The seventh is a plain one, as all that are far.
            let star = if near { star(at) } else { star(0) };
            let radius = match star {
                _ if !near => 5.0,
                // Two go around each other: they need more room.
                Star::Two => f64::from(layout.ground.radius) * 0.6,
                _ => f64::from(layout.ground.radius),
            };
            draw_star(picture, star, *middle, radius, seconds);
        }
    }

    /// Meteors: their tails. One that falls has the brightest.
    fn draw_meteors(&self, picture: &mut Picture, layout: &Layout, states: &[State; ALL]) {
        let falls = self.moment.as_ref().filter(|moment| moment.ms < HITS).map(|moment| moment.id);
        let mut learnt = self.learnt;
        if let Some(id) = falls {
            learnt[NODES[id].chain] -= 1;
        }
        let bright = |id: usize| falls == Some(id) || states[id] == State::Open;
        still::tails(picture, layout, &learnt, bright);
    }

    /// Organ: a column for each chain, as high as what is learnt of it.
    fn draw_pillars(&self, picture: &mut Picture, layout: &Layout, states: &[State; ALL]) {
        for (at, foot) in layout.cells.iter().enumerate() {
            let (mut top, mut lit) = (foot[1] - 9, false);
            for id in chain(at) {
                let Spot { at: [x, y], .. } = layout.spots[id];
                let part = self.lit(id, states[id]);
                let from = top;
                top += (f64::from(y - top) * part) as i32;
                lit |= part > 0.0;
                if part < 1.0 {
                    let dots = (y..from).step_by(4);
                    dots.for_each(|y| picture.set(x, y, Tone::Glacier));
                }
            }
            let radius = layout.spots[chain(at).start].radius;
            organ::pillar(picture, *foot, top, radius, lit);
            shape::hexagon(
                picture,
                [foot[0], top],
                radius,
                if lit { [Tone::Snow; 2] } else { [Tone::Night, Tone::Shade] },
            );
        }
    }

    /// Hive: the cells that are free, and the ore beside the planet.
    fn draw_field(&self, picture: &mut Picture, game: &Match, layout: &Layout) {
        let radius = layout.spots[0].radius;
        let Some(([x, y], free)) = layout.cells.split_last() else { return };
        for cell in free {
            let mut dots = Picture::new(2 * radius as usize, 2 * radius as usize, Tone::Snow);
            ring(&mut dots, [radius; 2], radius, Tone::Shade);
            for (at, _) in dots.tones.iter().enumerate().filter(|(_, tone)| **tone == Tone::Shade) {
                let [x, y] = [at as i32 % (2 * radius) - radius, at as i32 / (2 * radius) - radius];
                if (x + 2 * y).rem_euclid(5) == 0 {
                    picture.set(cell[0] + x, cell[1] + y, Tone::Shade);
                }
            }
        }
        let big = radius > 21;
        let sign = sprite(if big { Sheet::SignsBig } else { Sheet::Signs }, "ore");
        let up = sign.height / 2 + if big { 6 } else { 5 };
        sign.draw(picture, x - sign.width / 2, y - up, Paint::default());
        text::centred(
            picture,
            &self.ore(game).to_string(),
            *x,
            y + if big { 9 } else { 3 },
            false,
            Tone::Snow,
        );
    }

    /// Hive: the doors between the cells of a chain. Light goes through them.
    fn draw_doors(&self, picture: &mut Picture, layout: &Layout, states: &[State; ALL]) {
        for id in 0..ALL {
            let Some(before) = before(id) else { continue };
            let [[x, y], [u, v]] = [before, id].map(|id| layout.spots[id].at.map(f64::from));
            let long = (u - x).hypot(v - y);
            let (right, down) = ((u - x) / long, (v - y) / long);
            let lit = self.lit(id, states[id]);
            let (half, tone) = match states[before] {
                _ if lit > 0.0 => (1.0 + 7.0 * lit, Tone::Snow),
                State::Learnt => (3.0, Tone::Snow),
                _ => (1.0, Tone::Shade),
            };
            let middle = [(x + u) / 2.0, (y + v) / 2.0];
            for (right_of, below) in (-12..=12).flat_map(|y| (-12..=12).map(move |x| (x, y))) {
                let at = [middle[0].floor() + f64::from(right_of), middle[1].floor() + f64::from(below)];
                let [a, b] = [at[0] + 0.5 - middle[0], at[1] + 0.5 - middle[1]];
                if (a * right + b * down).abs() <= 2.6 && (b * right - a * down).abs() <= half {
                    picture.set(at[0] as i32, at[1] as i32, tone);
                }
            }
        }
    }

    /// The ore that is seen: it goes when the star hits.
    fn ore(&self, game: &Match) -> i32 {
        let now = payer(game).map_or(0, |(_, ore)| ore);
        self.moment.as_ref().map_or(now, |moment| if moment.ms < HITS { moment.ore.0 } else { moment.ore.1 })
    }

    /// Its hexagon and its name.
    fn draw_skill(&self, picture: &mut Picture, spot: &Spot, id: usize, state: State) {
        let chosen = self.hand == Some(id);
        let (face, border, ink) = match state {
            State::Learnt => (Tone::Snow, Tone::Snow, Tone::Night),
            State::Open => (Tone::Shade, Tone::Snow, Tone::Snow),
            State::Dear(_) => (Tone::Night, Tone::Glacier, Tone::Glacier),
            State::Closed(_) | State::Missing => (Tone::Night, Tone::Shade, Tone::Shade),
        };
        let (face, border) = match self.eyes {
            Some(side) if state == State::Learnt => (Tone::side(side as u8), Tone::side(side as u8)),
            _ => (face, border),
        };
        // A small one has no sign: it is a spot of its state.
        let face = match state {
            _ if spot.radius >= 10 => face,
            State::Dear(_) => Tone::Glacier,
            State::Closed(_) | State::Missing => Tone::Shade,
            _ => face,
        };
        let [x, y] = spot.at;
        let x = x + self.shaken.filter(|_| chosen).map_or(0, motion::shake);
        let larger = if spot.radius > 12 { LARGER } else { 1 };
        let radius = spot.radius + if chosen { larger } else { 0 };
        // What changes flaps over, and what opened sends out a ring.
        let since = self.moment.as_ref().map_or(f64::INFINITY, |moment| {
            let at = if moment.id == id { TURNS } else { OPENS };
            if moment.was[id] != state && moment.ms >= at { moment.ms - at } else { f64::INFINITY }
        });
        let opened = self.moment.as_ref().is_some_and(|moment| matches!(moment.was[id], State::Closed(_)));
        // The trails run out from the planet, and each skill comes as its trail is there.
        let comes = self.comes(id);
        if comes < 0.0 {
            return;
        }
        let since = since.min(if comes < motion::FLAP { comes } else { f64::INFINITY });
        let swaps = matches!(look(), 0 | 4) || NODES[id].chain == self.chain();
        let since = self.swapped.filter(|_| swaps).unwrap_or(since);
        if self.swapped.is_none() && since < 400.0 && (opened || state == State::Learnt) {
            let out = radius + 2 + (since / 30.0) as i32;
            ring(picture, [x, y], out, if since < 200.0 { Tone::Snow } else { Tone::Glacier });
        }
        motion::flap(picture, [x - radius, y - radius, 2 * radius, 2 * radius], since, |picture| {
            if chosen {
                shape::hexagon(picture, [x, y], radius + 2, [Tone::Night, Tone::Snow]);
                shape::hexagon(
                    picture,
                    [x, y],
                    radius,
                    [face, if state == State::Learnt { face } else { Tone::Night }],
                );
            } else {
                shape::hexagon(picture, [x, y], radius, [face, border]);
            }
            if spot.radius < 10 {
                return;
            }
            let sheet = if spot.radius >= BIG { Sheet::SignsBig } else { Sheet::Signs };
            let sign = sprite(sheet, if state == State::Missing { "guide" } else { NODES[id].sign() });
            let paint = Paint { ink: Some(ink), ..Paint::default() };
            sign.draw(picture, x - sign.width / 2, y - sign.height / 2, paint);
        });
        // What is missing is ore.
        if matches!(state, State::Dear(_)) && spot.radius >= 13 {
            let paint = Paint { look: Look::Off, ..Paint::default() };
            sprite(Sheet::Signs, "ore").draw(picture, x + radius / 2 - 2, y + radius / 2 - 3, paint);
        }
        let Some(Label { x, y, room }) = spot.label else { return };
        let x = x + if chosen { LARGER } else { 0 };
        let tone = match state {
            _ if chosen => Tone::Snow,
            State::Closed(_) | State::Missing => Tone::Glacier,
            _ => Tone::Pale,
        };
        let (first, second) = text::whole(NODES[id].name(), room);
        let up = if second.is_some() { 6 } else { 0 };
        for (row, name) in (0..).zip([Some(first), second].into_iter().flatten()) {
            let y = y - up + row * 12;
            picture.fill(x - 2, y - 2, text::width(name, false) + 4, LETTERS + 4, Tone::Night);
            text::line(picture, name, x, y, false, tone);
        }
    }

    /// The ore of the base that pays, and the head.
    fn draw_head(&self, picture: &mut Picture, game: &Match, zones: &Zones, plan: &Plan) {
        let y = plan.head;
        // The hive has it in its middle.
        if let Some((base, now)) = payer(game).filter(|_| look() != 2) {
            let next = game.answers().forecast.state.stores.get(&base).map_or(0, |store| store.ore) - now;
            let sign = zones.sign("ore");
            sign.draw(picture, 10, y + (LETTERS_BIG - sign.height) / 2, Paint::default());
            let (words, y) = (self.ore(game).to_string(), y + (LETTERS_BIG - LETTERS) / 2);
            let left = 10 + sign.width + 4;
            text::line(picture, &words, left, y, false, Tone::Snow);
            // On a low screen a name stands there.
            if next != 0 && (look() != 0 || !plan.upright || plan.field[3] >= 220) {
                let left = left + text::width(&words, false) + 2;
                text::line(picture, &column::signed(next), left, y, false, Tone::Glacier);
            }
        }
        // Through the eyes of a rival it is his screen.
        let (title, tone) = match self.eyes {
            Some(side) => (called(side), Tone::side(side as u8)),
            None => (word!("skills.title"), Tone::Snow),
        };
        let right = if zones.upright { zones.width - 12 } else { plan.plate[0] - 12 };
        text::line(picture, title, right - text::width(title, true), y, true, tone);
    }
}

/// Slow at both ends.
fn smooth(part: f64) -> f64 {
    part * part * (3.0 - 2.0 * part)
}

/// The planet of the match. From some radius on only its upper rim is seen, with the own land on it.
fn planet(game: &Match, radius: i32) -> Vec<ball::Spot> {
    let state = game.state();
    let ground = Ball::new(state.n);
    let [right, up, middle] = ball::opens(state, &ground);
    if radius < 100 {
        return ground.spots(state, [right, up, middle], radius);
    }
    let away = Vec3::new(-up.x, -up.y, -up.z);
    ground.rim(state, [right, middle, away], radius, 110 - radius)
}

/// A hexagon of one line.
fn ring(picture: &mut Picture, [x, y]: [i32; 2], radius: i32, tone: Tone) {
    let high = |aside: i32| radius - (f64::from(aside) * 0.5774) as i32;
    let half = (f64::from(radius) * 0.866) as i32;
    for aside in 0..half {
        for (u, v) in [(x + aside, high(aside)), (x - 1 - aside, high(aside))] {
            picture.set(u, y + v - 1, tone);
            picture.set(u, y - v, tone);
        }
    }
    picture.fill(x + half, y - high(half), 1, 2 * high(half), tone);
    picture.fill(x - 1 - half, y - high(half), 1, 2 * high(half), tone);
}

/// The light of the hit runs over the screen.
fn draw_ring(picture: &mut Picture, [x, y]: [i32; 2], ms: f64, most: f64) {
    if !(0.0..520.0).contains(&ms) {
        return;
    }
    for (late, tone) in [(0.0, Tone::Snow), (90.0, Tone::Glacier), (180.0, Tone::Shade)] {
        let far = 10.0 + (ms - late) * 0.3;
        if ms < late || far > most {
            continue;
        }
        let many = (far * 6.3) as i32;
        for step in 0..many {
            let (sin, cos) = (f64::from(step) / far).sin_cos();
            picture.set(x + (sin * far).round() as i32, y - (cos * far).round() as i32, tone);
        }
    }
}

/// The star on its way down, and its flash.
fn draw_falling(picture: &mut Picture, [x, y]: [i32; 2], ms: f64) {
    if ms >= HITS {
        let left = 1.0 - (ms - HITS) / 260.0;
        if left > 0.0 {
            shape::star(picture, [x, y], 26.0 * left, false, Tone::Snow);
        }
        return;
    }
    let from = [f64::from(x) + 0.55 * f64::from(y + 20), -20.0];
    let at = |ms: f64| {
        let part = (ms / HITS).max(0.0).powf(1.6);
        [from[0] + (f64::from(x) - from[0]) * part, from[1] + (f64::from(y) - from[1]) * part]
    };
    for step in (0..150).rev() {
        let [u, v] = at(ms - f64::from(step)).map(|at| at.round() as i32);
        let (wide, tone) = match step {
            0..30 => (3, Tone::Snow),
            30..80 => (2, Tone::Glacier),
            _ => (1, Tone::Shade),
        };
        picture.fill(u - wide / 2, v - wide / 2, wide, wide, tone);
    }
    shape::star(picture, at(ms).map(|at| at.round() as i32), 11.0, false, Tone::Snow);
}

/// The plate of the one in hand: a scene, its name, what it does, its price, and why it cannot be learnt now.
fn draw_plate(
    picture: &mut Picture,
    about: &(Vec<Side>, String),
    plan: &Plan,
    id: usize,
    (state, price): (State, i32),
) {
    let [place, scene] = plan.plate(id, state, !about.0.is_empty());
    let [left, top, wide, high] = scene;
    plate::bare(picture, place);
    // The new ones have no scene yet.
    picture.fill(left, top, wide, high, Tone::Glacier);
    let (x, mut y) = if plan.upright {
        (left + wide + plate::FREE, place[1] + plate::FREE)
    } else {
        (place[0] + plate::FREE, top + high + plate::FREE)
    };
    let row = text::line_height(false);
    text::line(picture, NODES[id].name(), x, y, false, Tone::Night);
    y += row + text::words(picture, NODES[id].line(), x, y + row, plan.room(), Tone::Shade) * row;
    if has_price(state) {
        let price = price.to_string();
        text::line(picture, &price, x, y, false, Tone::Night);
        let right = x + text::width(&price, false) + 3;
        sprite(Sheet::Signs, "ore").draw(picture, right, y - 2, Paint::default());
        y += row;
    }
    if let Some(words) = ending(state, id) {
        y += text::words(picture, &words, x, y, plan.room(), Tone::Night) * row;
    }
    // A stone for each rival that has it, as on the bar of land.
    let (sides, words) = about;
    for (at, side) in sides.iter().enumerate() {
        bar::stone(picture, [x + 9 * at as i32, y, 7, 9], Some(*side as u8));
    }
    if !sides.is_empty() {
        text::line(picture, words, x + 9 * sides.len() as i32 + 3, y, false, Tone::Night);
    }
}

/// The plate says the price where ore is all that is asked for.
fn has_price(state: State) -> bool {
    matches!(state, State::Open | State::Dear(_))
}

/// The last words of the plate.
fn ending(state: State, id: usize) -> Option<String> {
    if state == State::Learnt { Some(word!("skill.learnt").into()) } else { why(state, id) }
}

fn others(game: &Match) -> Vec<Side> {
    game.state().sides.iter().copied().filter(|side| *side != PLAYER).collect()
}

/// A side at the start of a sentence.
fn called(side: Side) -> &'static str {
    match side {
        Side::Red => "Red",
        Side::Yellow => "Yellow",
        Side::Green => "Green",
        Side::Blue => "Blue",
    }
}

/// The moments of a match: its start, its middle, all learnt.
#[derive(Clone, Copy)]
enum At {
    Start,
    Middle,
    End,
}

fn scene(look: Option<usize>, at: At) -> Box<Play> {
    let red = "allow unit\nred 6 38-42 63 73\nred rank1 38 41";
    let (ore, more, learnt, found): (i32, String, &[usize], &[usize]) = match at {
        At::Start => {
            let found = "skills red rank2 panels crossing drill harvest tower";
            (14, format!("{red}\n{found}\nskills blue rank2"), &[], &[11, 12, 14, 15, 17])
        }
        At::Middle => {
            let found = "skills red rank2 rank3 panels crossing again drill harvest deep tower high";
            let learnt = "learnt red rank2 panels crossing drill\nlearnt blue rank2 drill";
            let blue = "skills blue rank2 rank3 drill harvest";
            let found = format!("{red}\nred rank2 63\n{found}\n{blue}\n{learnt}");
            (15, found, &[11, 14], &[11, 12, 14, 15, 17, 18])
        }
        At::End => {
            let all = "rank2 rank3 panels crossing again drill harvest deep tower high";
            let blue = "skills blue rank2 rank3 drill harvest\nlearnt blue rank2 rank3 drill harvest";
            let more = format!("{red}\nred rank3 63\nskills red {all}\n{blue}\nlearnt red {all}");
            (23, more, &[10, 11, 12, 13, 14, 15, 16, 17, 18, 19], &[])
        }
    };
    let sides = "sides red yellow blue\nyellow 2 3\nbase 2\nyellow rank1 3";
    let yellow = match at {
        At::Start => "skills yellow drill",
        At::Middle => "skills yellow rank2 panels drill\nlearnt yellow panels",
        At::End => "skills yellow rank2 panels drill\nlearnt yellow rank2 panels drill",
    };
    let first = hand::land(&format!("{sides}\n{more}\n{yellow}\nstore 40 {ore} 7"));
    let level = campaign().swap_remove(10);
    let mut rivals = level.rivals.clone();
    rivals.extend(rivals.first().map(|rival| Rival { side: Side::Yellow, ..*rival }));
    let mut play = Box::new(Play::holding(Match::start(&Level { first, rivals, ..level }), Hand::default()));
    // Rivals cannot learn the new ones: so much is made up.
    let [yellow, blue]: [&[usize]; 2] = match at {
        At::Start => [&[], &[]],
        At::Middle => [&[17, 18], &[11]],
        At::End => [&[14, 17, 18, 19], &[11, 12]],
    };
    yellow.iter().for_each(|id| play.tree.own.rivals[Side::Yellow as usize][*id] = true);
    blue.iter().for_each(|id| play.tree.own.rivals[Side::Blue as usize][*id] = true);
    for id in learnt.iter().chain(found) {
        play.tree.own.found[*id] = true;
    }
    learnt.iter().for_each(|id| play.tree.own.learnt[*id] = true);
    if let Some(look) = look {
        sketch(look);
    } else {
        LOOK.set(4);
    }
    play
}

pub(crate) const SCENES: &[Scene] = &[
    ("turn-start", || scene(None, At::Start)),
    ("turn-middle", || scene(None, At::Middle)),
    ("turn-all", || scene(None, At::End)),
    ("sky-start", || scene(Some(0), At::Start)),
    ("sky-middle", || scene(Some(0), At::Middle)),
    ("sky-all", || scene(Some(0), At::End)),
    ("organ-start", || scene(Some(1), At::Start)),
    ("organ-middle", || scene(Some(1), At::Middle)),
    ("organ-all", || scene(Some(1), At::End)),
    ("chart-start", || scene(Some(3), At::Start)),
    ("chart-middle", || scene(Some(3), At::Middle)),
    ("chart-all", || scene(Some(3), At::End)),
    ("trails-start", || scene(Some(4), At::Start)),
    ("trails-middle", || scene(Some(4), At::Middle)),
    ("trails-all", || scene(Some(4), At::End)),
    ("suns-start", || scene(Some(5), At::Start)),
    ("suns-middle", || scene(Some(5), At::Middle)),
    ("suns-all", || scene(Some(5), At::End)),
    ("meteors-start", || scene(Some(6), At::Start)),
    ("meteors-middle", || scene(Some(6), At::Middle)),
    ("meteors-all", || scene(Some(6), At::End)),
    ("hive-start", || scene(Some(2), At::Start)),
    ("hive-middle", || scene(Some(2), At::Middle)),
    ("hive-all", || scene(Some(2), At::End)),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;

    /// No name touches another one, a skill or an edge, whatever is in hand, on all three.
    #[test]
    fn names_stand_apart_on_every_screen() {
        let looks: Vec<_> = [4, 7, 8].map(|look| std::thread::spawn(move || faults(look))).into();
        let wrong: Vec<_> = looks.into_iter().flat_map(|look| look.join().unwrap()).collect();
        assert!(wrong.is_empty(), "{} faults\n{}", wrong.len(), wrong[..wrong.len().min(40)].join("\n"));
    }

    fn faults(look: usize) -> Vec<String> {
        let learnt = "skills red rank2 rank3 panels crossing again drill harvest deep tower high\n\
            learnt red rank2\nskills blue rank2 drill\nlearnt blue rank2 drill";
        let first = hand::land(&format!("{}\n{learnt}\nstore 40 13 7", hand::RED));
        let game = Match::start(&Level { first, ..campaign().swap_remove(10) });
        let screens = [
            (780, 1688, 2.0, 47.0, 34.0),
            (1170, 2400, 3.0, 47.0, 34.0),
            (390, 800, 1.0, 0.0, 0.0),
            (1170, 1402, 2.0, 0.0, 0.0),
            (585, 701, 1.0, 0.0, 0.0),
            (520, 740, 2.0, 0.0, 0.0),
            (640, 1136, 2.0, 20.0, 0.0),
            (1440, 856, 1.0, 0.0, 0.0),
            (1920, 1036, 1.0, 0.0, 0.0),
            (2532, 1082, 3.0, 0.0, 21.0),
        ];
        let mut wrong = Vec::new();
        for (width, height, density, above, below) in screens {
            // The trails in all three ways to show rivals.
            RIVALS.set(look.saturating_sub(6));
            LOOK.set(if look > 6 { 4 } else { look });
            let screen = Screen { width, height, density, covered: [above, 0.0, below, 0.0] };
            let zones = Zones::new(&screen);
            for id in 0..ALL {
                let mut tree = Tree::with(Some(id), Own { found: [true; ALL], ..Own::default() });
                tree.step(&game, &zones, 1.0, true);
                tree.step(&game, &zones, 1.0, true);
                let mut picture = screen.picture();
                let plan = Plan::new(&zones);
                let words = text::written(|| tree.draw(&mut picture, &game, &zones));
                let spots = tree.layout(&plan).spots;
                let case = format!("{look} {}x{} {}", zones.width, zones.height, NODES[id].name());
                for (i, (one, [x, y, w, h])) in words.iter().enumerate() {
                    if *x < 0 || x + w > zones.width || *y < zones.top {
                        wrong.push(format!("{case}: {one} leaves the picture"));
                    }
                    for (other, [u, v, a, b]) in &words[..i] {
                        let apart = x + w < *u || u + a < *x || y + h < *v || v + b < *y;
                        if !apart && one != other {
                            wrong.push(format!("{case}: {one} on {other}"));
                        }
                    }
                    let own = (0..ALL).any(|id| NODES[id].name().contains(one.as_str()));
                    for (at, spot) in spots.iter().enumerate().filter(|_| own) {
                        let [u, v] = spot.at;
                        let near = [u.clamp(*x, x + w) - u, v.clamp(*y, y + h) - v];
                        if near[0].pow(2) + near[1].pow(2) < (spot.radius * 86 / 100).pow(2) {
                            wrong.push(format!("{case}: {one} on the sign of {}", NODES[at].name()));
                        }
                    }
                }
                for (i, one) in spots.iter().enumerate() {
                    for other in &spots[..i] {
                        let far =
                            f64::from(one.at[0] - other.at[0]).hypot(f64::from(one.at[1] - other.at[1]));
                        if far < f64::from(one.radius + other.radius) * 0.9 {
                            wrong.push(format!("{case}: signs at {:?} and {:?}", one.at, other.at));
                        }
                    }
                }
                for spot in &spots {
                    let [x, y] = spot.at;
                    let low = if zones.upright { plan.plate[1] } else { zones.height };
                    if x < spot.radius * 86 / 100 || y + spot.radius > low {
                        wrong.push(format!("{case}: a sign at {x} {y} leaves its field"));
                    }
                }
            }
        }
        wrong
    }
}

#[cfg(test)]
mod after {
    use crate::{Game, Input, Screen};

    #[test]
    fn the_match_goes_on_after_a_skill() {
        for (width, height) in [(3136, 1420), (1440, 856)] {
            let mut game = Game::scene("sky-start").unwrap();
            game.input(Input::Screen(Screen { width, height, density: 1.0, covered: [0.0; 4] }));
            let run = |game: &mut Game, name: &str| {
                let begun = std::time::Instant::now();
                (0..60).for_each(|_| drop(game.frame(0.05)));
                println!("{width}x{height} {name}: {:?}", begun.elapsed());
            };
            run(&mut game, "open");
            for control in [8, 21, 20] {
                game.input(Input::Control(control));
                run(&mut game, &format!("control {control}"));
            }
            for (x, y) in [(0.612, 0.5), (0.5, 0.45), (0.55, 0.6), (0.45, 0.7), (0.58, 0.62), (0.53, 0.55)] {
                let (x, y) = (x * width as f32, y * height as f32);
                game.input(Input::Hover { x, y });
                run(&mut game, "hover");
                game.input(Input::Press { id: 1, x, y });
                game.input(Input::Release { id: 1, x, y });
                let said = game.said().replace("\n", " / ");
                run(&mut game, &format!("tap {x} {y} {said}"));
            }
        }
    }
}
