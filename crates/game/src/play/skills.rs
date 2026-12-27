//! The skills on the screen: nine pipes in three chains, one of them in hand.

use kit::column::{self, Column, Piece, Slim, State as Look, Tag};
use kit::sprite::{Look as Tones, Paint, Sheet, Sprite};
use kit::{Picture, Tone, bar, motion};
use rules::{Command, Side, Skill, TileId, learnable, skill_price};

use super::Play;
use super::hand::{self, Hand, RED};
use super::hud::{Zones, sprite};
use crate::match_::{Match, PLAYER};
use crate::scenes::Scene;
use crate::{Control, Input, Key};

/// Low enough that nothing of a pipe is seen.
const AWAY: i32 = -50;
/// Between two chains.
const GAP: i32 = 8;
/// What the one in hand stands higher.
const HIGHER: i32 = 14;
/// Milliseconds until all columns have sunk, and all pipes.
const SINKS: f64 = 120.0;
const CLIMBS: f64 = 400.0;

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

/// How it is drawn: its small sign, and the thing of 1.0 it opens.
pub(crate) fn drawing(skill: Skill) -> (&'static str, Option<&'static Sprite>) {
    let unit = |name| Some(sprite(Sheet::Units, name));
    let tile = |name| Some(sprite(Sheet::Tiles, name));
    match skill {
        Skill::Rank2 => ("rank-2", unit("unit-2")),
        Skill::Guard => ("guard", None),
        Skill::Rank3 => ("rank-3", unit("unit-3")),
        Skill::Panels => ("energy", tile("panels")),
        Skill::Crossing => ("crossing", None),
        Skill::Again => ("twice", None),
        Skill::Drill => ("ore", tile("drill")),
        Skill::Harvest => ("harvest", None),
        Skill::Deep => ("deep", None),
        Skill::Tower => ("tower", None),
        Skill::High => ("high-tower", None),
    }
}

fn spoken(skill: Skill) -> &'static str {
    match skill {
        Skill::Rank2 => "Rank 2",
        Skill::Guard => "Guard",
        Skill::Rank3 => "Rank 3",
        Skill::Panels => "Panels",
        Skill::Crossing => "Crossing",
        Skill::Again => "Move again",
        Skill::Drill => "Drill",
        Skill::Harvest => "Harvest",
        Skill::Deep => "Deep drill",
        Skill::Tower => "Tower",
        Skill::High => "High tower",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Learnt,
    Open,
    /// So much ore is missing.
    Dear(i32),
    /// The skill before it is missing.
    Closed,
}

fn state(game: &Match, skill: Skill) -> State {
    let missing = price(game, skill) - payer(game).map_or(0, |(_, ore)| ore);
    match skill.before() {
        _ if has(game, skill) => State::Learnt,
        Some(before) if !has(game, before) => State::Closed,
        _ if missing > 0 => State::Dear(missing),
        _ => State::Open,
    }
}

/// What a touch did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Touched {
    /// It is not for the pipes.
    Past,
    Held,
    /// Another pipe is in hand.
    Chose,
    /// This cannot be learnt now.
    Refused,
    Learn(Command),
}

/// Where a pipe stands: from the left, its width, its height.
type Stand = (i32, i32, i32);

/// The pipes as they move, and the finger on them. The default is not on the screen.
#[derive(Default)]
pub(crate) struct Tree {
    /// The pipe in hand, as long as there are pipes.
    hand: Option<Skill>,
    /// They sink.
    goes: bool,
    /// Milliseconds since they were called, or began to sink.
    ms: f64,
    /// The finger that is down, and whether it has only touched the one in hand.
    held: Option<(u32, bool)>,
    /// The one in hand was learnt just now: what it cost, and for how many milliseconds light climbs.
    learnt: Option<(i32, f64)>,
    shaken: Option<f64>,
}

impl Tree {
    /// Nothing happens where nothing can be learnt.
    pub fn open(&mut self, game: &Match) {
        let first = cheapest(game).or(found(game).first().copied());
        *self = Self { hand: first, ..Self::default() };
    }

    pub fn close(&mut self) {
        (self.goes, self.ms, self.held) = (true, 0.0, None);
    }

    /// The pipes answer.
    pub fn is_open(&self) -> bool {
        self.hand.is_some() && !self.goes
    }

    /// There is something of the pipes on the screen.
    pub fn is_there(&self) -> bool {
        self.hand.is_some()
    }

    /// The skill in hand, as long as the pipes answer.
    pub fn in_hand(&self) -> Option<Skill> {
        self.hand.filter(|_| !self.goes)
    }

    /// Goes on by some seconds. True while something moves.
    pub fn step(&mut self, seconds: f64, still: bool) -> bool {
        if self.hand.is_none() {
            return false;
        }
        let ms = seconds * 1000.0;
        self.ms = if still { f64::INFINITY } else { self.ms + ms };
        if self.goes && self.ms >= SINKS {
            *self = Self::default();
            return true;
        }
        self.shaken = self.shaken.map(|before| before + ms).filter(|ms| *ms < 240.0);
        let climbs = |(cost, before): (i32, f64)| (cost, if still { f64::INFINITY } else { before + ms });
        self.learnt = self.learnt.map(climbs).filter(|(_, ms)| *ms < CLIMBS + SINKS);
        let risen = SINKS + motion::RISE_NEXT * 8.0 + 160.0;
        self.goes || self.ms < risen || self.shaken.is_some() || self.learnt.is_some()
    }

    /// Where a skill stands when nothing moves.
    fn stand(&self, zones: &Zones, skill: Skill) -> Stand {
        let slim = ((zones.width - 68) / 8).min(36);
        let (place, hand) = (skill as i32, self.hand.map_or(0, |hand| hand as i32));
        let left = (zones.width - column::WIDTH - 2 * GAP - 8 * slim).div_euclid(2);
        let wider = if place > hand { column::WIDTH - slim } else { 0 };
        let (least, each) = if zones.upright { (30, 10) } else { (40, 7) };
        let high = zones.bottom + least + each * skill.tier();
        let x = left + place * slim + place / 3 * GAP + wider;
        if place == hand { (x, column::WIDTH, high + HIGHER) } else { (x, slim, high) }
    }

    /// Where a finger hits it.
    fn place(&self, zones: &Zones, skill: Skill) -> column::Place {
        let (x, width, high) = self.stand(zones, skill);
        if self.hand == Some(skill) {
            return column::place(&zones.floor(), x, high);
        }
        [x, zones.height - high - 8, width, high + 8]
    }

    /// The pipe that is seen there.
    fn under(&self, game: &Match, zones: &Zones, x: i32) -> Option<Skill> {
        found(game).iter().copied().find(|skill| {
            let (left, width, _) = self.stand(zones, *skill);
            (left..left + width).contains(&x)
        })
    }

    pub fn touch(&mut self, game: &Match, zones: &Zones, input: Input) -> Touched {
        match input {
            Input::Press { id, x, y } => {
                let (x, y) = zones.pixel(x, y);
                let Some(skill) = self.under(game, zones, x) else { return Touched::Past };
                if y < self.place(zones, skill)[1] {
                    return Touched::Past;
                }
                if self.held.is_some() {
                    return Touched::Held;
                }
                self.held = Some((id, self.hand == Some(skill)));
                self.take(skill)
            }
            Input::Move { id, x, y } if self.held.is_some_and(|(finger, _)| finger == id) => {
                let (x, _) = zones.pixel(x, y);
                let skill = self.under(game, zones, x);
                if skill != self.hand {
                    self.held = Some((id, false));
                }
                skill.map_or(Touched::Held, |skill| self.take(skill))
            }
            Input::Release { id, x, y } => match self.held.take_if(|(finger, _)| *finger == id) {
                Some((_, true)) if self.under(game, zones, zones.pixel(x, y).0) == self.hand => {
                    self.learn(game)
                }
                Some(_) => Touched::Held,
                None => Touched::Past,
            },
            Input::Cancel { id } if self.held.take_if(|(finger, _)| *finger == id).is_some() => Touched::Held,
            _ => Touched::Past,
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
            State::Dear(_) | State::Closed => {
                self.shaken = Some(0.0);
                Touched::Refused
            }
        }
    }

    /// The next pipe comes into hand.
    pub fn next(&mut self, game: &Match) -> Touched {
        let skills = found(game);
        let next = skills.iter().find(|skill| Some(**skill) > self.hand).or(skills.first());
        next.map_or(Touched::Held, |next| self.take(*next))
    }

    /// An arrow: the pipe beside the one in hand.
    pub fn go(&mut self, game: &Match, key: Key) -> Touched {
        let skills = found(game);
        let to = match key {
            Key::Left | Key::Down => skills.iter().rev().find(|skill| Some(**skill) < self.hand),
            _ => skills.iter().find(|skill| Some(**skill) > self.hand),
        };
        to.map_or(Touched::Held, |to| self.take(*to))
    }

    /// Presses a pipe by its number among the controls.
    pub fn press(&mut self, game: &Match, control: usize) -> Touched {
        match found(game).get(control) {
            Some(skill) if self.hand != Some(*skill) => self.take(*skill),
            Some(_) => self.learn(game),
            None => Touched::Past,
        }
    }

    pub fn controls(&self, game: &Match, zones: &Zones) -> Vec<Control> {
        let control =
            |skill: &Skill| Control { name: said(game, *skill), place: self.place(zones, *skill), on: true };
        if self.is_open() { found(game).iter().map(control).collect() } else { Vec::new() }
    }

    /// The one in hand, in words.
    pub fn said(&self, game: &Match) -> String {
        self.hand.map_or(String::new(), |skill| said(game, skill))
    }

    pub fn draw(&self, picture: &mut Picture, game: &Match, zones: &Zones) {
        for &skill in found(game).iter().filter(|_| self.is_there()) {
            let (x, width, height) = self.stand(zones, skill);
            let ms = self.ms - SINKS - motion::RISE_NEXT * f64::from(skill as u8);
            let high = match () {
                () if self.goes => AWAY + motion::sink(self.ms, height - AWAY),
                () if ms <= 0.0 => continue,
                () => AWAY + motion::rise(ms, height - AWAY),
            };
            let above = if Some(skill) == self.hand {
                self.draw_hand(picture, game, zones, (x, width, high))
            } else {
                draw_slim(picture, game, skill, (x, width, high))
            };
            draw_stones(picture, game, skill, x + (width + 1) / 2, above);
        }
    }

    /// The one in hand is a whole column. Gives how high it ends with what stands on it.
    fn draw_hand(&self, picture: &mut Picture, game: &Match, zones: &Zones, stand: Stand) -> i32 {
        let Some(skill) = self.hand else { return 0 };
        let (x, _, height) = stand;
        let (sign, thing) = drawing(skill);
        let state = state(game, skill);
        let climbs = self.learnt.filter(|_| state == State::Learnt);
        let tag = |text| Some(Tag { price: vec![ore(), Piece::text(text)], change: Vec::new() });
        let sinks = climbs.map_or(0.0, |(_, ms)| (ms - CLIMBS).max(0.0));
        let plain = Column::new(thing.unwrap_or(sprite(Sheet::Tiles, "plain")), zones.big);
        let pressed = state == State::Open && self.held.is_some_and(|(_, taps)| taps);
        let touch = if pressed { column::PRESSED } else { 0 };
        let above = height + touch + plain.stands.height + 1;
        Column {
            sign: thing.is_none().then(|| sprite(Sheet::SignsBig, sign)),
            state: if matches!(state, State::Dear(_) | State::Closed) { Look::Dark } else { Look::Ready },
            ring: state == State::Open || climbs.is_some_and(|(_, ms)| ms < CLIMBS),
            light: match (state, climbs) {
                (_, Some((_, ms))) => motion::climb(ms, height),
                (State::Learnt, None) => height,
                _ => 0,
            },
            tag: match (state, climbs) {
                (_, Some((cost, _))) => tag(cost.to_string()),
                (State::Learnt, None) => None,
                _ => tag(price(game, skill).to_string()),
            },
            sunk: height - motion::sink(sinks, height),
            ..plain
        }
        .draw(picture, x + self.shaken.map_or(0, motion::shake), height + touch);
        above
    }
}

fn ore() -> Piece {
    Piece::sign(sprite(Sheet::Signs, "ore"))
}

/// A slim pipe with its sign on the front. Gives how high its stones lie.
fn draw_slim(picture: &mut Picture, game: &Match, skill: Skill, (x, width, height): Stand) -> i32 {
    let (name, thing) = drawing(skill);
    let sign = sprite(Sheet::Signs, name);
    let state = state(game, skill);
    let (look, ink) = match state {
        State::Learnt => (Tones::Learnt, Tone::side(PLAYER as u8)),
        State::Open => (Tones::Plain, Tone::Snow),
        State::Dear(_) | State::Closed => (Tones::Closed, Tone::Glacier),
    };
    // The upper edge of the front, as the slim column has it.
    let front = height - 2 * ((width - 1) / 6) - ((3 * width + 5) / 10).max(3);
    let light = if state == State::Learnt { front - 5 - sign.height } else { 0 };
    let closed = matches!(state, State::Dear(_) | State::Closed);
    Slim { width, closed, light, side: PLAYER as u8 }.draw(picture, x, height);
    // Signs of ink are one tone, those of 1.0 have their own.
    let paint = Paint { side: PLAYER as u8, look, ink: thing.is_none().then_some(ink) };
    let y = picture.height as i32 - front + 3;
    sign.draw(picture, x + (width - sign.width + 1) / 2, y, paint);
    height + 3
}

/// A stone for each rival that has it, above a pipe.
fn draw_stones(picture: &mut Picture, game: &Match, skill: Skill, middle: i32, above: i32) {
    let sides = rivals(game, skill);
    let left = middle - (sides.len() as i32 * 8) / 2;
    let y = picture.height as i32 - above - 9;
    for (place, &side) in sides.iter().enumerate() {
        bar::stone(picture, [left + place as i32 * 8, y, 7, 9], Some(side as u8));
    }
}

fn rivals(game: &Match, skill: Skill) -> Vec<Side> {
    let state = game.state();
    let learnt = |side: &Side| *side != PLAYER && state.learnt[*side as usize].contains(&skill);
    state.sides.iter().copied().filter(learnt).collect()
}

/// A pipe in words: "Guard, 11 ore, can be learnt, blue has it".
fn said(game: &Match, skill: Skill) -> String {
    let (cost, state) = (price(game, skill), state(game, skill));
    let what = match state {
        State::Learnt => "learnt",
        State::Open => "can be learnt",
        State::Dear(_) => "too dear",
        State::Closed => "needs the skill before",
    };
    let mut words = vec![spoken(skill).to_owned()];
    if state != State::Learnt {
        words.push(format!("{cost} ore"));
    }
    words.push(what.into());
    words.extend(
        rivals(game, skill).into_iter().map(|side| format!("{} has it", crate::controls::name(side))),
    );
    words.join(", ")
}

/// The land of the pictures, with skills. `more`: what was learnt. `hand`: the pipe in it.
fn scene(ore: i32, more: &str, hand: Option<Skill>) -> Box<Play> {
    let skills = "skills rank2 guard rank3 panels crossing again drill harvest deep";
    let mut play = hand::scene(&format!("{RED}\npanels 41\n{skills}\n{more}"), ore, false, Hand::default());
    play.tree.hand = hand;
    play
}

pub(crate) const SCENES: &[Scene] = &[
    ("skills-column", || scene(5, "", None)),
    ("skills-column-low", || scene(2, "", None)),
    ("skills", || scene(5, "", Some(Skill::Rank2))),
    ("skills-dear", || scene(7, "learnt red drill", Some(Skill::Harvest))),
    ("skills-learnt", || {
        let yellow = "sides red yellow blue\nyellow 2 3\nbase 2\nyellow rank1 3\nlearnt yellow rank2 panels";
        let learnt = "learnt red rank2 panels drill\nlearnt blue rank2 drill harvest";
        scene(12, &format!("{yellow}\n{learnt}"), Some(Skill::Guard))
    }),
    ("skills-closed", || scene(9, "learnt red rank2 panels", Some(Skill::Again))),
];

#[cfg(test)]
mod tests {
    use rules::apply;

    use super::*;
    use crate::Key;
    use crate::play::table::{PHONE, Table};

    /// The scene on the screen of a phone.
    fn table(ore: i32, more: &str) -> Table {
        let mut table = Table::new(1);
        table.play = *scene(ore, more, None);
        table.wait();
        table
    }

    impl Table {
        fn pipe(&mut self, name: &str) {
            let controls = self.play.tree.controls(self.game(), &Zones::new(&self.shared.screen));
            let pipe = controls.iter().find(|control| control.name.starts_with(name)).expect("it is there");
            let [x, y, width, _] = pipe.place;
            self.tap(x + width / 2, y + 20);
        }

        fn key(&mut self, key: Key) {
            crate::place::Place::input(&mut self.play, &mut self.shared, Input::Key(key));
            self.wait();
        }

        fn in_hand(&self) -> String {
            self.play.tree.said(self.game())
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
        assert!(table.shared.save.playing.as_ref().unwrap().state().skills.is_empty());
        table.column("Skills");
        assert_eq!(table.in_hand(), "Panels, 4 ore, can be learnt");
    }

    #[test]
    fn two_taps_learn_and_undo_takes_it_back() {
        let mut table = table(5, "");
        let before = table.game().state().clone();
        let learn = Command::Learn(40, Skill::Drill);
        table.column("Skills");
        assert_eq!(table.in_hand(), "Rank 2, 4 ore, can be learnt");
        table.pipe("Drill");
        assert_eq!(table.game().kept(), []);
        table.pipe("Drill");
        assert_eq!(table.game().kept(), [learn]);
        assert_eq!(*table.game().state(), apply(&before, learn).unwrap().0);
        assert_eq!(table.in_hand(), "Drill, learnt");
        table.pipe("Drill");
        assert_eq!(table.game().kept(), [learn]);
        assert!(table.control("Undo").is_none() && table.control("End turn").is_none());
        // The sky leads back.
        table.tap(130, 120);
        let drills = |table: &Table| table.game().answers().realms[0].prices.iter().any(|p| p.1 == 3);
        assert!(drills(&table));
        table.column("Undo");
        assert_eq!(*table.game().state(), before);
        assert!(!drills(&table) && table.control("Skills").is_some());
    }

    #[test]
    fn what_cannot_be_learnt_shakes() {
        let mut table = table(7, "learnt red drill");
        table.column("Skills");
        for (name, said) in [
            ("Harvest", "Harvest, 9 ore, too dear"),
            ("Deep drill", "Deep drill, 13 ore, needs the skill before"),
        ] {
            table.pipe(name);
            assert_eq!(table.in_hand(), said);
            let touched = table.play.tree.learn(table.shared.save.playing.as_ref().unwrap());
            assert_eq!(touched, Touched::Refused);
            table.pipe(name);
        }
        assert_eq!(table.game().kept(), []);
    }

    #[test]
    fn a_drag_goes_through_all_pipes_and_learns_none() {
        let game = table(5, "").shared.save.playing.unwrap();
        let mut table = Table::new(1);
        let (zones, tree) = (Zones::new(&table.shared.screen), &mut table.play.tree);
        tree.open(&game);
        let mut seen = vec![tree.hand.unwrap()];
        tree.touch(&game, &zones, Input::Press { id: 1, x: 3.0, y: 1600.0 });
        for x in (0..780).chain((0..780).rev()) {
            let input = Input::Move { id: 1, x: x as f32, y: 900.0 };
            if tree.touch(&game, &zones, input) == Touched::Chose {
                seen.push(tree.hand.unwrap());
            }
        }
        let all = found(&game);
        let back = all.iter().rev().skip(1);
        assert_eq!(seen, all.iter().chain(back).copied().collect::<Vec<_>>());
        assert_eq!(tree.touch(&game, &zones, Input::Release { id: 1, x: 3.0, y: 1600.0 }), Touched::Held);
    }

    #[test]
    fn keys_go_through_the_pipes_learn_and_go_back() {
        let mut table = table(5, "");
        table.column("Skills");
        for _ in 0..3 {
            table.key(Key::Next);
        }
        table.key(Key::Right);
        table.key(Key::Left);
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
        let mut tree = Tree::default();
        let ends = |tree: &mut Tree| assert!((0..60).any(|_| !tree.step(1.0 / 60.0, false)));
        tree.open(&game);
        ends(&mut tree);
        assert!(matches!(tree.learn(&game), Touched::Learn(_)));
        ends(&mut tree);
        tree.close();
        ends(&mut tree);
        assert!(!tree.is_there());
    }
}
