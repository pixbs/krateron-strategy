//! What happened, shown: each event of the rules as a short movement.
//!
//! The rules are always ahead. A [`Motion`] only knows the way from one state to the next; whoever taps in between drops
//! it and shows the next state.

use std::collections::HashMap;
use std::slice;

use kit::sprite::Sheet;
use kit::store::{Stock, store};
use kit::{Picture, Tone, motion};
use planet::Frame;
use planet::build::acts::pictures;
use planet::build::marks::Marks;
use planet::build::moving::{LEAVES, Move};
use planet::build::run::{Goes, Times};
use planet::build::world::{Pose, Unit};
use rules::{
    Command, Cover, Event, HARVEST, Purchase, Rank, SALVAGE, Side, Skill, State, Store, TileId, apply, gate,
    neighbours, realm, steps,
};

use super::stage::{Room, Stage};
use crate::match_::colour;
use crate::place::Still;
use crate::scenes::Scene;

/// Pictures a second, and the most of them that a movement may have.
const BEAT: f64 = 12.;
const LONGEST: u32 = 12;
const LOST: Pose = Pose::Breaking { done: false, picture: 0 };
const GONE: Pose = Pose::Out { done: false, picture: 0 };
/// Less motion: the end is there at once and flashes for so many pictures.
const FLASH: u32 = 2;
/// Through a gate a unit sinks beside a tower that lights up, its light flies to the other one, and it comes up there.
const SINKS: u32 = 4;
const FLIES: u32 = 3;
const GATE: u32 = 2 * SINKS + FLIES;
/// One hop of the ore that a harvest brings.
const HOP: u32 = 5;

/// Something that happens to a tile, from one picture to another.
#[derive(Clone, Debug)]
struct Act {
    what: What,
    from: u32,
    to: u32,
}

#[derive(Clone, Debug)]
enum What {
    Event(Event),
    /// What was bought here is taken back.
    Undone(TileId),
    /// Spires that are cleared bring ore to this base.
    Harvest {
        at: TileId,
        base: TileId,
        ore: i32,
    },
}

pub(crate) struct Motion {
    before: State,
    after: State,
    acts: Vec<Act>,
    /// Tiles that flash, for less motion.
    flash: Vec<TileId>,
    long: u32,
    time: f64,
    /// A unit or a base is taken.
    strikes: bool,
}

impl Motion {
    /// `events` lead from `before` to `after`. `still`: less motion.
    pub fn new(before: &State, after: &State, events: &[Event], still: bool) -> Self {
        let mut new = Self::from(before, after, still);
        if still {
            // Where a unit only left nothing is to be seen.
            let left =
                |at: &TileId| events.iter().any(|e| matches!(e, Event::Moved { from, .. } if from == at));
            new.flash.retain(|at| !left(at));
            new.harvest(before.side, events, 0, FLASH);
            return new;
        }
        new.strikes = strikes(events);
        let target =
            events.iter().find_map(|e| if let Event::Moved { to, .. } = e { Some(*to) } else { None });
        let moved = events.iter().find_map(|event| match event {
            Event::Moved { from, to, unit } => Some((*from, *to, unit.side)),
            _ => None,
        });
        let is_gate = moved.is_some_and(|(from, to, side)| gate(before, from, to, side).is_some());
        let walk = moved
            .filter(|_| !is_gate)
            .map(|(from, to, side)| Times::of(way(before, from, to, side).len(), new.strikes));
        let start = if is_gate { GATE } else { walk.map_or(0, Times::all) };
        // What meets on a tile comes one after the other, all else at the same time.
        let mut free: HashMap<TileId, u32> = HashMap::new();
        for event in events {
            let (tiles, long) = match event {
                Event::Moved { to, .. } => (vec![*to], start),
                Event::Cleared { at, .. } => (vec![*at], 3),
                Event::BaseTaken { at, .. } | Event::Claimed { at, .. } => (vec![*at], 4),
                Event::Taken { at, .. } => (vec![*at], pictures(LOST)),
                Event::Ranked { at, .. } => (vec![*at], pictures(Pose::Growing(0))),
                Event::Made { at, what: Purchase::Unit, .. } => (vec![*at], pictures(Pose::Rising(0))),
                Event::Joined { gone, .. } => (vec![*gone], 4),
                Event::Fell { tiles, units, .. } => {
                    (tiles.clone(), if units.is_empty() { 3 } else { pictures(LOST) })
                }
                Event::Dark { at, .. } => (vec![*at], pictures(GONE)),
                Event::BaseMoved { to: at, .. }
                | Event::BaseFounded { at, .. }
                | Event::Made { at, .. }
                | Event::Spread { to: at, .. } => (vec![*at], 6),
                Event::Idle { .. } | Event::Income { .. } => (Vec::new(), 6),
                Event::Turn { .. } | Event::Won { .. } | Event::Midway { .. } => continue,
            };
            let struck = strikes(slice::from_ref(event));
            let clears = matches!(event, Event::Cleared { at, .. } if target == Some(*at));
            let walk = walk.filter(|_| struck || clears);
            let long = walk.filter(|_| struck).map_or(long, |walk| long.min(LONGEST - walk.lands()));
            let from = match event {
                // It falls when the strike lands, and what is in the way while the unit comes near.
                _ if let Some(walk) = walk => {
                    if struck {
                        walk.lands()
                    } else {
                        start - long
                    }
                }
                Event::Moved { .. } => 0,
                _ => {
                    let free = tiles.iter().filter_map(|at| free.get(at)).fold(start, |a, b| a.max(*b));
                    free.min(LONGEST - long)
                }
            };
            let to = from + long;
            if walk.is_none() {
                free.extend(tiles.iter().map(|at| (*at, to)));
            }
            new.acts.push(Act { what: What::Event(event.clone()), from, to });
        }
        new.harvest(before.side, events, start, start + HOP);
        new.long = new.acts.iter().map(|act| act.to).max().unwrap_or(0);
        for act in &mut new.acts {
            if let What::Event(Event::Idle { .. }) = act.what {
                act.to = new.long;
            }
        }
        new
    }

    fn harvest(&mut self, side: Side, events: &[Event], from: u32, to: u32) {
        let knows = |skill| self.after.learnt[side as usize].contains(&skill);
        let (spires, built) = (knows(Skill::Harvest), knows(Skill::Salvage));
        for event in events {
            let Event::Cleared { at, cover } = *event else { continue };
            let ore = match cover {
                Cover::Spires if spires => HARVEST,
                Cover::Panels | Cover::Drill | Cover::Tower | Cover::High if built => SALVAGE,
                _ => continue,
            };
            // What falls with the land of a rival brings nothing.
            let realm = realm(&self.after, at).filter(|realm| realm.side == side);
            if let Some(base) = realm.and_then(|realm| realm.base) {
                self.acts.push(Act { what: What::Harvest { at, base, ore }, from, to });
            }
        }
    }

    /// So many pictures later, and with so many after it in which nothing moves.
    pub fn later(mut self, lead: u32, rest: u32) -> Self {
        for act in &mut self.acts {
            (act.from, act.to) = (act.from + lead, act.to + lead);
        }
        self.long += lead + rest;
        self
    }

    /// Where ore hops over a tile at this moment, and how high.
    pub fn hops(&self) -> Vec<(TileId, i32)> {
        let now = self.picture();
        let hop = |act: &Act| match act.what {
            What::Harvest { at, .. } if (act.from..act.to).contains(&now) && !self.over() => {
                Some((at, if self.flash.is_empty() { motion::hop(now - act.from, 0) } else { 0 }))
            }
            _ => None,
        };
        self.acts.iter().filter_map(hop).collect()
    }

    #[cfg(test)]
    pub fn moves(&self) -> Vec<Move> {
        self.moment(self.picture()).1
    }

    /// The base to which ore still comes, and how much of it.
    pub fn comes(&self) -> Option<(TileId, i32)> {
        let left = |act: &Act| act.to.saturating_sub(self.picture().max(act.from)) as i32;
        self.acts.iter().find_map(|act| match act.what {
            What::Harvest { base, ore, .. } => Some((base, ore * left(act) / (act.to - act.from) as i32)),
            _ => None,
        })
    }

    /// From a state back to the one before it: what was bought sinks, a move is taken back at once.
    pub fn undo(before: &State, after: &State, still: bool) -> Self {
        let mut new = Self::from(before, after, still);
        if still {
            return new;
        }
        let units = |state: &State| state.tiles.iter().filter(|tile| tile.unit.is_some()).count();
        let sold = units(before) > units(after);
        for (at, (old, now)) in before.tiles.iter().zip(&after.tiles).enumerate() {
            let sinks = sold && old.unit.is_some() && now.unit.is_none();
            let made = matches!(old.cover, Cover::Panels | Cover::Drill | Cover::Tower | Cover::High);
            let built = made && old.cover != now.cover;
            if built || sinks {
                new.long = if sinks { pictures(Pose::Rising(0)) } else { 4 };
                new.acts.push(Act { what: What::Undone(at), from: 0, to: new.long });
            }
        }
        new
    }

    fn from(before: &State, after: &State, still: bool) -> Self {
        let mut new = Self {
            before: before.clone(),
            after: after.clone(),
            acts: Vec::new(),
            flash: Vec::new(),
            long: 0,
            time: 0.,
            strikes: false,
        };
        if still {
            let seen = |state: &State, at: TileId| {
                let tile = state.tiles[at];
                (tile.side, tile.cover, tile.unit.map(|unit| (unit.side, unit.rank)))
            };
            new.flash = (0..after.tiles.len()).filter(|at| seen(before, *at) != seen(after, *at)).collect();
            new.long = if new.flash.is_empty() { 0 } else { FLASH };
            new.before = after.clone();
        }
        new
    }

    /// Goes on by some seconds. True if there is a new picture.
    pub fn step(&mut self, seconds: f64) -> bool {
        let last = self.picture();
        self.time += seconds;
        self.picture() != last
    }

    fn picture(&self) -> u32 {
        ((self.time * BEAT + 1e-6) as u32).min(self.long)
    }

    pub fn over(&self) -> bool {
        self.picture() == self.long
    }

    /// Seconds it takes in all.
    pub fn long(&self) -> f64 {
        f64::from(self.long) / BEAT
    }

    /// Puts the picture of this moment on the stage; after the last one that is the next state and nothing else.
    pub fn show(&self, stage: &mut Stage, marks: &Marks) {
        if self.over() {
            return stage.show(&self.after, marks);
        }
        let (state, moves) = self.moment(self.picture());
        let flash = marks.flash.iter().chain(&self.flash).copied().collect();
        stage.play(&state, &Marks { flash, ..marks.clone() }, moves);
    }

    /// What the store of a base shows at this moment: income climbs in it.
    pub fn store(&self, base: TileId) -> Option<Store> {
        let mut store = *self.after.stores.get(&base)?;
        let now = self.picture();
        for act in &self.acts {
            if let What::Event(Event::Income { at, change, .. }) = act.what
                && at == base
            {
                let left = |all: i32| all * act.to.saturating_sub(now) as i32 / (act.to - act.from) as i32;
                store -= Store { ore: left(change.ore), energy: left(change.energy) };
            }
        }
        Some(store)
    }

    /// What stands there in a picture, and what moves.
    fn moment(&self, picture: u32) -> (State, Vec<Move>) {
        let (mut state, mut moves) = (self.before.clone(), Vec::new());
        for act in self.acts.iter().filter(|act| act.from <= picture) {
            match &act.what {
                What::Undone(at) if act.to <= picture => state.tiles[*at] = self.after.tiles[*at],
                What::Undone(at) => {
                    let left = (act.to - 1 - picture) as u8;
                    if self.after.tiles[*at].unit.is_none()
                        && let Some(unit) = state.tiles[*at].unit.take()
                    {
                        moves.push(stand(*at, unit.rank, Pose::Rising(left)));
                    } else {
                        let share = grown(state.tiles[*at].cover, f64::from(left + 1) / 5.);
                        moves.push(Move::Rise { at: *at, share });
                    }
                }
                What::Harvest { .. } => {}
                What::Event(event) if act.to <= picture => {
                    finish(&mut state, event);
                    // On new land it has moved already, and kneels at once.
                    if let Event::Made { at, what: Purchase::Unit, .. } = *event {
                        state.tiles[at].unit = self.after.tiles[at].unit;
                    }
                }
                What::Event(event) => self.during(&mut state, &mut moves, event, act, picture - act.from),
            }
        }
        (state, moves)
    }

    /// Picture `i` of an event.
    fn during(&self, state: &mut State, moves: &mut Vec<Move>, event: &Event, act: &Act, i: u32) {
        let part = |of: u32| (f64::from(i + 1) / f64::from(of)).min(1.);
        // The last picture is the one after the movement.
        let share = part(act.to - act.from + 1);
        match *event {
            Event::Moved { from, to, unit } if let Some(towers) = gate(&self.before, from, to, unit.side) => {
                state.tiles[from].unit = None;
                let all = pictures(Pose::Rising(0));
                let rises = |left: u32| Pose::Rising((left * all / SINKS).saturating_sub(1) as u8);
                let lit = |at, i: u32| Move::Claim { at, share: f64::from(i + 1) / f64::from(SINKS) };
                match i {
                    ..SINKS => moves.extend([stand(from, unit.rank, rises(SINKS - i)), lit(towers[0], i)]),
                    _ if i < SINKS + FLIES => moves.push(Move::Fly {
                        from: towers[0],
                        to: towers[1],
                        side: colour(&self.before, unit.side) + 1,
                        share: 1.3 * f64::from(i - SINKS + 1) / f64::from(FLIES) - 0.1,
                    }),
                    _ => {
                        let i = i - SINKS - FLIES;
                        moves.extend([stand(to, unit.rank, rises(i + 1)), lit(towers[1], i)]);
                    }
                }
            }
            Event::Moved { from, to, unit } => {
                state.tiles[from].unit = None;
                let way = way(&self.before, from, to, unit.side);
                let goes = if self.strikes { Goes::Strikes } else { Goes::Through };
                moves.push(Move::Walk { way, rank: unit.rank as u8, picture: i as u8, goes });
            }
            Event::Taken { at, unit, .. } => {
                state.tiles[at].unit = None;
                // all of the fall, in as many pictures as there are
                let picture = (i + 1) * pictures(LOST) / (act.to - act.from) - 1;
                let pose = Pose::Breaking { done: unit.acted, picture: picture as u8 };
                moves.push(stand(at, unit.rank, pose));
            }
            Event::Dark { at, unit } => {
                state.tiles[at].unit = None;
                let pose = Pose::Out { done: unit.acted, picture: i as u8 };
                moves.push(stand(at, unit.rank, pose));
            }
            Event::Claimed { at, .. } => {
                finish(state, event);
                moves.push(Move::Claim { at, share: part(3) });
            }
            Event::Cleared { at, .. } | Event::BaseTaken { at, .. } | Event::Joined { gone: at, .. } => {
                moves.push(Move::Fall { at, share });
            }
            Event::BaseMoved { from, to, side } => {
                // The light is there after half of the time, then the base rises.
                if i < 3 {
                    moves.push(Move::Fly {
                        from,
                        to,
                        side: colour(&self.before, side) + 1,
                        share: 1.3 * part(3) - 0.1,
                    });
                } else {
                    finish(state, event);
                    moves.push(Move::Rise { at: to, share: f64::from(i - 2) / 4. });
                }
            }
            Event::BaseFounded { at, .. } => {
                if i < 4 {
                    let tiles = realm(state, at).map(|realm| realm.tiles).unwrap_or_default();
                    moves.extend(tiles.into_iter().map(|at| Move::Dark { at }));
                }
                if i > 1 {
                    finish(state, event);
                    moves.push(Move::Rise { at, share: f64::from(i - 1) / 5. });
                }
            }
            Event::Fell { ref tiles, ref units, .. } => {
                moves.extend(tiles.iter().map(|at| Move::Dark { at: *at }));
                for (at, unit) in units {
                    state.tiles[*at].unit = None;
                    moves.push(stand(*at, unit.rank, Pose::Breaking { done: unit.acted, picture: i as u8 }));
                }
            }
            Event::Idle { at, .. } => moves.push(Move::Fall { at, share: LEAVES }),
            Event::Made { at, what: Purchase::Unit, .. } => {
                moves.push(stand(at, Rank::One, Pose::Rising(i as u8)));
            }
            Event::Made { at, .. } | Event::Spread { to: at, .. } => {
                finish(state, event);
                moves.push(Move::Rise { at, share: grown(state.tiles[at].cover, share) });
            }
            Event::Ranked { at, rank, .. } => {
                state.tiles[at].unit = None;
                moves.push(stand(at, rank, Pose::Growing(i as u8)));
            }
            Event::Income { .. } | Event::Turn { .. } | Event::Won { .. } | Event::Midway { .. } => {}
        }
    }
}

fn strikes(events: &[Event]) -> bool {
    events.iter().any(|event| matches!(event, Event::Taken { .. } | Event::BaseTaken { .. }))
}

fn stand(at: TileId, rank: Rank, pose: Pose) -> Move {
    Move::Stand { at, unit: Unit { rank: rank as u8, pose } }
}

/// How much of it stands: a high tower was half of itself before.
fn grown(cover: Cover, share: f64) -> f64 {
    if cover == Cover::High { (1. + share) / 2. } else { share }
}

/// What an event leaves on the tiles.
pub(super) fn finish(state: &mut State, event: &Event) {
    let tiles = &mut state.tiles;
    match *event {
        Event::Taken { at, .. } | Event::Dark { at, .. } => tiles[at].unit = None,
        Event::Moved { from, to, unit } => {
            tiles[from].unit = None;
            tiles[to].unit = Some(unit);
        }
        Event::Claimed { at, side, .. } => tiles[at].side = Some(side),
        Event::Cleared { at, .. } | Event::BaseTaken { at, .. } | Event::Joined { gone: at, .. } => {
            tiles[at].cover = Cover::Empty;
        }
        Event::BaseMoved { to: at, .. } | Event::BaseFounded { at, .. } => tiles[at].cover = Cover::Base,
        Event::Fell { ref tiles, .. } => {
            tiles.iter().for_each(|at| (state.tiles[*at].side, state.tiles[*at].unit) = (None, None));
        }
        Event::Made { at, what, side } => match what {
            Purchase::Panels => tiles[at].cover = Cover::Panels,
            Purchase::Drill => tiles[at].cover = Cover::Drill,
            Purchase::Tower => tiles[at].cover = Cover::Tower,
            Purchase::High => tiles[at].cover = Cover::High,
            _ => {
                tiles[at].unit =
                    Some(rules::Unit { side, rank: Rank::One, born: state.turn, acted: false, ember: false })
            }
        },
        Event::Ranked { at, rank, .. } => {
            tiles[at].unit = tiles[at].unit.map(|unit| rules::Unit { rank, acted: true, ..unit });
        }
        Event::Spread { to, .. } => tiles[to].cover = Cover::Spires,
        Event::Idle { .. }
        | Event::Income { .. }
        | Event::Turn { .. }
        | Event::Won { .. }
        | Event::Midway { .. } => {}
    }
}

/// The shortest way over land of a side; the last tile may be anybody's, and lie behind one tile of water. Through a gate
/// it is as long as the land is.
pub(super) fn way(state: &State, from: TileId, to: TileId, side: Side) -> Vec<TileId> {
    // so many through its own land, and one out of it
    let (mut last, shores) = walked(state, from, to, side, steps(state, side) as usize + 1);
    if !last.contains_key(&to) {
        let water = |at: &TileId| !state.tiles[*at].land && neighbours(state.n, *at).contains(&to);
        let shore = shores.into_iter().find(|at| neighbours(state.n, *at).iter().any(water));
        last.extend(shore.map(|shore| (to, shore)));
    }
    if !last.contains_key(&to) {
        last = walked(state, from, to, side, state.tiles.len()).0;
    }
    let mut way = vec![to];
    while let Some(at) = last.get(&way[way.len() - 1]).filter(|at| **at != way[way.len() - 1]) {
        way.push(*at);
    }
    way.reverse();
    way
}

/// For each tile up to so many steps away the one before it, and where the last step may begin.
fn walked(
    state: &State,
    from: TileId,
    to: TileId,
    side: Side,
    steps: usize,
) -> (HashMap<TileId, TileId>, Vec<TileId>) {
    let mut last = HashMap::from([(from, from)]);
    let mut edge = vec![from];
    let mut shores = vec![from];
    for _ in 0..steps {
        for at in std::mem::take(&mut edge) {
            for near in neighbours(state.n, at) {
                if !last.contains_key(near) && (*near == to || state.tiles[*near].side == Some(side)) {
                    last.insert(*near, at);
                    edge.push(*near);
                }
            }
        }
        if last.contains_key(&to) {
            break;
        }
        shores.extend(&edge);
    }
    (last, shores)
}

pub(crate) const SCENES: &[Scene] = &[("events", || Box::new(Still(events)))];

/// What stands around tile 2 of a planet beside red's base on 0, what is done there, and the pictures to show.
/// Without a command the drill on 2 is taken back.
type Shown = (&'static str, Option<Command>, [u32; 4]);
const TAKE: Option<Command> = Some(Command::Move { from: 1, to: 2 });
const EVENTS: [Shown; 14] = [
    ("red 1-3\nred rank2 1", Some(Command::Move { from: 1, to: 3 }), [1, 2, 3, 4]),
    ("red 1\nred rank1 1", TAKE, [5, 6, 7, 10]),
    ("red 1 2\nstore 0 9 9", Some(Command::Unit(2)), [1, 4, 7, 10]),
    ("red 1\nstore 0 9 9", Some(Command::Beyond { base: 0, at: 2 }), [1, 5, 9, 13]),
    ("red 1-3 5\npanels 3\nstore 0 9 9", Some(Command::Panels(2)), [0, 2, 3, 5]),
    ("red 1-3 5\nstore 0 9 9", Some(Command::Drill(2)), [1, 2, 3, 5]),
    ("red 1-3 5\ndrill 2", None, [0, 1, 2, 3]),
    ("red 1-3 5\nred rank2 2\nstore 0 9 9", Some(Command::Rank(2)), [1, 4, 7, 10]),
    ("red 1 5\nyellow 2 3\nbase 3\nred rank2 1\nyellow rank1 2", TAKE, [2, 5, 7, 9]),
    ("red 1 2\nred rank3 2@0 1@1", Some(Command::End), [0, 2, 3, 4]),
    ("red 1 5\nyellow 2 3 6 15\nbase 2\nred rank3 1", TAKE, [2, 5, 7, 10]),
    ("red 1 5\nyellow 2 6 14 15\nbase 15\nred rank1 1", TAKE, [5, 7, 9, 11]),
    ("red 1 5\nspires 3 13 15\nspread 100", Some(Command::End), [0, 2, 3, 5]),
    ("red 1-3 5\ndrill 1 2\nstore 0 0 2", Some(Command::End), [0, 2, 4, 6]),
];
/// Pixels of a moment, and of the planet it is cut from.
const CELL: [i32; 2] = [60, 42];
const WHOLE: usize = 236;

/// A row of moments for each, as many rows side by side as the picture has room for.
fn events(picture: &mut Picture) {
    let beside = (picture.width as i32 / (4 * CELL[0])).max(1);
    for (i, (stands, command, pictures)) in EVENTS.iter().enumerate() {
        let (stands, spread) = stands.split_once("\nspread").map_or((*stands, " 0"), |(a, b)| (a, b));
        let sides = if stands.contains("yellow") { "sides red yellow\n" } else { "" };
        let text = format!(
            "planet 3\n{sides}spread{spread}\nland 0-8 10 11 13-15 34 36 37 40\nred 0\nbase 0\n{stands}"
        );
        let before: State = text.parse().unwrap_or_else(|mistake| panic!("scene {i}: {mistake}"));
        let (after, events) = command.map_or_else(
            || {
                let mut after = before.clone();
                after.tiles[2].cover = Cover::Empty;
                (after, Vec::new())
            },
            |command| apply(&before, command).unwrap_or_else(|why| panic!("scene {i}: {why:?}")),
        );
        let mut stage = Stage::new(&before);
        let frame = Frame { width: WHOLE, height: WHOLE, above: 0., below: 0., point: 1.5 };
        let room = Room { x: 0, y: 0, frame };
        stage.step(0., room, true);
        let [x, y] = stage.at(2, 0.).expect("beside the middle");
        for (k, at) in pictures.iter().enumerate() {
            let mut motion = match command {
                Some(_) => Motion::new(&before, &after, &events, false),
                None => Motion::undo(&before, &after, false),
            };
            motion.step(f64::from(*at) / BEAT);
            motion.show(&mut stage, &Marks::default());
            stage.step(0., room, true);
            let mut whole = Picture::new(WHOLE, WHOLE, Tone::Glacier);
            stage.draw(&mut whole);
            let i = i as i32;
            let to = [(i % beside * 4 + k as i32) * CELL[0], i / beside * CELL[1]];
            for (dx, dy) in (0..CELL[1] - 1).flat_map(|dy| (0..CELL[0] - 1).map(move |dx| (dx, dy))) {
                if let Some(tone) = whole.at(x + dx - CELL[0] / 2, y + dy - CELL[1] * 3 / 5) {
                    picture.set(to[0] + dx, to[1] + dy, tone);
                }
            }
            if let (Some(Command::End), Some(now), Some(old)) =
                (command, motion.store(0), before.stores.get(&0))
            {
                let sign = |name| Sheet::Signs.sprite(name).expect("a scene names what is there");
                let next = after.stores[&0];
                let ore = Stock { sign: sign("ore"), broken: None, now: now.ore, next: next.ore - old.ore };
                store(picture, to[0] + 2, to[1] + 2, false, &[ore]);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../tests/golden/mod.rs"]
mod golden;

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// Every step of every golden game: its number, the state before, the one after, and what happened.
    fn steps() -> Vec<(State, State, Vec<Event>)> {
        let mut steps = Vec::new();
        for (_, level, commands) in golden::games() {
            let mut state = level.first;
            for command in commands {
                let (next, events) = apply(&state, command).unwrap();
                steps.push((state, next.clone(), events));
                state = next;
            }
        }
        steps
    }

    /// What of a state has a movement.
    fn seen(state: &State) -> impl PartialEq + std::fmt::Debug {
        let unit = |unit: rules::Unit| (unit.side, unit.rank);
        state.tiles.iter().map(|tile| (tile.side, tile.cover, tile.unit.map(unit))).collect::<Vec<_>>()
    }

    #[test]
    fn each_event_moves_and_leads_to_the_next_state() {
        let mut kinds = HashSet::new();
        for (before, after, events) in steps() {
            let motion = Motion::new(&before, &after, &events, false);
            assert!(motion.long <= LONGEST, "{events:?}");
            let (end, moves) = motion.moment(motion.long);
            assert_eq!((seen(&end), moves), (seen(&after), Vec::new()), "{events:?}");
            for event in &events {
                let &Event::Made { at, what: Purchase::Unit, .. } = event else { continue };
                assert_eq!(end.tiles[at].unit, after.tiles[at].unit, "on new land it kneels: {events:?}");
            }
            for act in &motion.acts {
                let What::Event(event) = &act.what else { unreachable!() };
                kinds.insert(std::mem::discriminant(event));
                let mut moves = Vec::new();
                (0..act.to - act.from)
                    .for_each(|i| motion.during(&mut before.clone(), &mut moves, event, act, i));
                assert!(!moves.is_empty() || matches!(event, Event::Income { .. }), "{event:?}");
            }
        }
        // All but the turn and the end of the game, which the planet does not show.
        assert_eq!(kinds.len(), 15);
    }

    #[test]
    fn through_a_gate_a_unit_sinks_at_one_tower_and_comes_up_at_the_other() {
        let text = "level 1\nplanet 4\nland 0-60 100\nskills tower high gate\nlearnt red tower high gate
            rival blue greedy hostility 0\nred 0-60\nblue 100\nbase 0 100\ntower 4 38\nred rank1 3";
        let before = rules::read_levels(text).unwrap().remove(0).first;
        let side = Side::Red;
        let to = (0..61).find(|&to| gate(&before, 3, to, side).is_some()).unwrap();
        assert!(!neighbours(4, 4).contains(&to) && neighbours(4, 38).contains(&to));
        assert!(neighbours(4, 3).iter().all(|&near| gate(&before, 3, near, side).is_none()));
        let (after, events) = apply(&before, Command::Move { from: 3, to }).unwrap();
        let motion = Motion::new(&before, &after, &events, false);
        assert!(motion.long <= LONGEST);
        let kinds: Vec<&str> = (0..motion.long)
            .map(|i| match motion.moment(i).1[..] {
                [Move::Stand { at: 3, .. }, Move::Claim { at: 4, .. }] => "sinks",
                [Move::Fly { from: 4, to: 38, .. }] => "flies",
                [Move::Stand { at, .. }, Move::Claim { at: 38, .. }] if at == to => "rises",
                _ => "something else",
            })
            .collect();
        assert_eq!(kinds.len(), GATE as usize);
        assert!(kinds.iter().all(|kind| *kind != "something else") && kinds[GATE as usize - 1] == "rises");
    }

    fn picture(stage: &mut Stage) -> Vec<Tone> {
        let frame = Frame { width: 96, height: 96, above: 0., below: 0., point: 1.5 };
        stage.step(0., Room { x: 0, y: 0, frame }, true);
        let mut picture = Picture::new(96, 96, Tone::Glacier);
        stage.draw(&mut picture);
        picture.tones
    }

    fn play(mut motion: Motion, stage: &mut Stage) {
        while !motion.over() {
            motion.show(stage, &Marks::default());
            picture(stage);
            motion.step(1. / BEAT);
        }
        motion.show(stage, &Marks::default());
    }

    #[test]
    fn a_movement_leaves_no_trace_on_the_planet() {
        // The first steps with each kind of event on each size of planet: all of them would take a minute.
        let mut met = HashMap::new();
        let mut steps = steps();
        steps.retain(|(before, _, events)| {
            let mut new = false;
            for event in events {
                let count = met.entry((before.n, std::mem::discriminant(event))).or_insert(0);
                *count += 1;
                new |= *count <= 4;
            }
            new
        });
        let threads = std::thread::available_parallelism().map_or(4, usize::from);
        std::thread::scope(|scope| {
            for part in steps.chunks(steps.len().div_ceil(threads)) {
                scope.spawn(move || {
                    for (before, after, events) in part {
                        let marks = Marks::default();
                        let (mut played, mut shown) = (Stage::new(before), Stage::new(before));
                        play(Motion::new(before, after, events, false), &mut played);
                        shown.show(after, &marks);
                        assert!(picture(&mut played) == picture(&mut shown), "{events:?}");
                        play(Motion::undo(after, before, false), &mut played);
                        shown.show(before, &marks);
                        assert!(picture(&mut played) == picture(&mut shown), "back from {events:?}");
                    }
                });
            }
        });
    }
}
