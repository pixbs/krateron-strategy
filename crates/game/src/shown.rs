//! A small scene inside a plate: a few tiles on which one thing is shown again and again.

use std::collections::HashMap;

use kit::column::signed;
use kit::plate::framed;
use kit::sprite::{Paint, Sheet};
use kit::{Picture, Tone, motion, text};
use planet::build::marks::Marks;
use planet::build::moving::Move;
use planet::build::run::Goes;
use planet::build::sphere::radius;
use planet::{Camera, Frame, View};
use rules::{
    Command, Cover, DRILL_EATS, Event, Rank, Refusal, Side, Skill, State, Store, TileId, apply, drill_gives,
    guard, income, needs, neighbours, realms, yields,
};

use crate::place::{self, Place, Shared};
use crate::play::motion::Motion;
use crate::play::signs;
use crate::play::skills::drawing;
use crate::play::stage::{Room, Stage};
use crate::scenes::Scene;
use crate::words::word;
use crate::{Control, Input};

/// Seconds for a command, and how long all stands still before the first one and after the last: together 1.6.
const STEP: f64 = 0.8;
const BEFORE: f64 = 0.4;
const AFTER: f64 = 1.2;
/// Pictures a second, and the last one that belongs to a command.
const BEAT: f64 = 12.;
const LAST: u32 = 9;
/// Units from edge to edge of the picture: the tile in the middle and those around it, near enough for large units. One
/// that stands above the middle does not fit in. In a picture of fewer pixels than `SMALL` no unit is large, so more
/// is seen.
const WIDE: [f64; 2] = [38., 52.];
const SMALL: usize = 103;
/// How far a unit gets that is not let in, one picture after the other, and when the rank it needs is seen.
const BOUNCE: [f64; 8] = [0.12, 0.26, 0.38, 0.44, 0.44, 0.32, 0.18, 0.06];
const EDGE: u32 = 3;
/// So long the tile that is closed flashes, and with it the tower that guards it.
const FLASH: u32 = 3;
/// When a unit has arrived.
const ARRIVED: u32 = 6;
/// So far above what stands on the tile, and how high the plate is.
const ABOVE: i32 = 3;
const HIGH: i32 = 15;

/// What is shown: a state, the tile in the middle, up to three commands.
struct Play {
    state: &'static str,
    middle: TileId,
    commands: &'static [Command],
    /// The tiles that say what they give, take or cost, and which of it: signs of `ore` and `energy`.
    tells: &'static [TileId],
    of: &'static [&'static str],
}

/// Of the planet, and what comes before each state: nothing grows, nobody wins.
const SIZE: usize = 4;
const HEAD: &str = "spread 0\ngoal land 100 turns 9\nland ";
const NONE: &[&str] = &[];
const ORE: &[&str] = &["ore"];
const ENERGY: &[&str] = &["energy"];
const BOTH: &[&str] = &["energy", "ore"];

const fn walk(from: TileId, to: TileId) -> Command {
    Command::Move { from, to }
}

// Around tile 2 lie 1 6 7 3 22 19, from the top to the right.

/// In the order of `Skill::ALL`.
const SKILLS: [Play; 20] = [
    Play {
        state: "0-8 19 22 24\nred 3 4 7 8 22 24\nblue 2\nbase 8\nstore 8 9 9\n\
            red rank1 3\nblue rank1 2",
        middle: 2,
        commands: &[Command::Rank(3), Command::End, walk(3, 2)],
        tells: &[],
        of: NONE,
    },
    Play {
        state: "0-8 19 22 24\nred 3 4 7 8 22 24\nblue 2\nbase 8\nstore 8 9 9\n\
            red rank2 3\nblue rank2 2",
        middle: 2,
        commands: &[Command::Rank(3), Command::End, walk(3, 2)],
        tells: &[],
        of: NONE,
    },
    Play {
        state: "0-8 19 22 24\nred 1-4 6-8 19 22 24\nbase 19\nstore 19 9 9",
        middle: 2,
        commands: &[Command::Panels(2), Command::Panels(7), Command::End],
        tells: &[2, 7],
        of: ENERGY,
    },
    Play {
        state: "6-11 16 19 20 22-24\nskills panels crossing\nlearnt red panels crossing\nred 6-11 20\n\
            base 8 20\nred rank1 6 7",
        middle: 2,
        commands: &[walk(7, 22), walk(6, 19)],
        tells: &[],
        of: NONE,
    },
    Play {
        state: "0-8 19 22 24\nskills panels crossing again\nlearnt red panels crossing again\n\
            red 3 4 7 8 22 24\nbase 8\nstore 8 9 9\nred rank1 3",
        middle: 2,
        commands: &[walk(3, 2), Command::Again(2), walk(2, 19)],
        tells: &[2],
        of: ENERGY,
    },
    Play {
        state: "0-8 19 22 24\nred 1-4 6-8 19 22 24\nbase 19\nstore 19 9 9",
        middle: 2,
        commands: &[Command::Drill(2), Command::End],
        tells: &[2],
        of: BOTH,
    },
    Play {
        state: "0-8 19 22 24\nskills drill harvest\nlearnt red drill harvest\nred 3 4 7 8 22 24\nbase 8\n\
            spires 1 2 6\nred rank1 3 7",
        middle: 2,
        commands: &[walk(3, 2), walk(7, 6)],
        tells: &[2, 6],
        of: ORE,
    },
    Play {
        state: "0-8 19 22 24\nskills drill harvest deep\nlearnt red drill harvest\nred 1-4 6-8 19 22 24\n\
            base 19\nstore 19 20 9\ndrill 2",
        middle: 2,
        commands: &[Command::End, Command::Learn(19, Skill::Deep), Command::End],
        tells: &[2],
        of: ORE,
    },
    Play {
        state: "0-3 5-8 15 19 22 24\nsides red blue\nallow tower\nred 2 3 7 8 19 22 24\nblue 0 1 5 6 15\n\
            base 8 0\nstore 8 9 9\nblue rank2 6",
        middle: 2,
        commands: &[Command::Tower(2), Command::End, walk(6, 7)],
        tells: &[],
        of: NONE,
    },
    Play {
        state: "0-3 5-8 15 19 22 24\nsides red blue\nallow tower high\nred 2 3 7 8 19 22 24\nblue 0 1 5 6 15\n\
            base 8 0\nstore 8 9 9\ntower 2\nblue rank3 6",
        middle: 2,
        commands: &[Command::High(2), Command::End, walk(6, 7)],
        tells: &[],
        of: NONE,
    },
    Play {
        state: "0-8 19 22 24\nskills tower high gate\nlearnt red tower high gate\nred 1-4 6-8 19 22 24\n\
            base 4\nstore 4 9 9\ntower 6 22\nred rank1 7",
        middle: 2,
        commands: &[walk(7, 19), Command::End, walk(19, 7)],
        tells: &[],
        of: NONE,
    },
    Play {
        state: "1 3 7 8 10 12 19 22 24\nskills walk\nlearnt red walk\nred 3 7 8 10 12 19 22 24\nbase 8\n\
            store 8 9 9\nred rank1 12",
        middle: 2,
        commands: &[walk(12, 1), Command::End, walk(1, 12)],
        tells: &[],
        of: NONE,
    },
    Play {
        state: "0-3 5-8 15 19 22 24\nsides red blue\nskills walk ram\nlearnt red walk ram\nred 3 7 8 22 24\n\
            blue 0-2 5 6 15 19\nbase 8 0\ntower 2\nred rank2 3 7",
        middle: 2,
        commands: &[walk(7, 6), walk(3, 2)],
        tells: &[],
        of: NONE,
    },
    Play {
        state: "0-8 19 22 24\nskills walk ram landing\nlearnt red walk ram landing\nred 3 4 7 8 22 24\n\
            base 8\nstore 8 9 9",
        middle: 2,
        commands: &[Command::Beyond { base: 8, at: 2 }, walk(2, 19)],
        tells: &[],
        of: NONE,
    },
    Play {
        state: "0-8 19 22 24\nskills bright\nred 1-4 6-8 19 22 24\nbase 19\nstore 19 20 9\npanels 2 7",
        middle: 2,
        commands: &[Command::End, Command::Learn(19, Skill::Bright), Command::End],
        tells: &[2, 7],
        of: ENERGY,
    },
    Play {
        state: "0-8 19 22 24\nskills bright ember\nlearnt red bright ember\nred 1-4 6 7 19 22\nbase 4\n\
            store 4 5 0\ndrill 7\nred rank2 2 1@1 3@1 6@1 19@1",
        middle: 2,
        commands: &[Command::End, Command::End],
        tells: &[2, 22],
        of: ENERGY,
    },
    Play {
        state: "0-8 19 22 24\nspread 100\nskills bright ember gardener\nlearnt red bright ember gardener\n\
            red 2-4 7 8 22 24\nbase 8\nspires 1",
        middle: 2,
        commands: &[Command::End, Command::End, Command::End],
        tells: &[],
        of: NONE,
    },
    Play {
        state: "0-3 5-8 15 19 22 24\nsides red blue\nskills salvage\nlearnt red salvage\nred 3 7 8 22 24\n\
            blue 0-2 5 6 15 19\nbase 8 0\npanels 2\ndrill 6\nred rank2 3 7",
        middle: 2,
        commands: &[walk(3, 2), walk(7, 6)],
        tells: &[2, 6],
        of: ORE,
    },
    Play {
        state: "0-8 19 22 24\nskills salvage barter\nlearnt red salvage barter\nred 1-4 6-8 19 22 24\nbase 2\n\
            store 2 1 9",
        middle: 2,
        commands: &[Command::Barter(2), Command::Barter(2)],
        tells: &[2],
        of: BOTH,
    },
    Play {
        state: "0-8 19 22 24\nskills salvage barter callup\nlearnt red salvage barter callup\n\
            red 1-4 6-8 19 22 24\nbase 2\nstore 2 9 9\nred rank1 1 4 6 7 8 24",
        middle: 2,
        commands: &[Command::Unit(3), Command::Unit(22)],
        tells: &[3, 22],
        of: ORE,
    },
];

/// In the order of `docs/play.md`, "The guide".
const PAGES: [Play; 9] = [
    // Land
    Play {
        state: "0-8 19 22 24\nred 2-4 22 24\nbase 4\nred rank1 24",
        middle: 2,
        commands: &[walk(24, 1), Command::End, walk(1, 6)],
        tells: &[],
        of: NONE,
    },
    // Ore
    Play {
        state: "0-8 19 22 24\nred 1-4 6-8 19 22 24\nbase 19\nstore 19 9 9",
        middle: 2,
        commands: &[Command::Drill(2), Command::Drill(7), Command::End],
        tells: &[2, 7, 19],
        of: ORE,
    },
    // Units
    Play {
        state: "0-3 5-8 15 19 22 24\nred 3 7 8 22 24\nblue 0-2 5 6\nbase 0 8\n\
            red rank1 22\nred rank2 3\nred rank3 7\nblue rank1 2\nblue rank2 6",
        middle: 2,
        commands: &[walk(22, 19), walk(3, 2), walk(7, 6)],
        tells: &[],
        of: NONE,
    },
    // Energy
    Play {
        state: "0-8 19 22 24\nred 1-4 6 7 19 22\nbase 4\nstore 4 5 1\npanels 7\nred rank2 2 1@1 3@1 6@1 19@1",
        middle: 2,
        commands: &[Command::End, Command::End],
        tells: &[2, 7, 22],
        of: ENERGY,
    },
    // Skills
    Play {
        state: "0-8 19 22 24\nskills rank2 panels\nred 1-4 6-8 19 22 24\nbase 2\nstore 2 20 9\nred rank1 3",
        middle: 2,
        commands: &[Command::Learn(2, Skill::Rank2), Command::Rank(3), Command::Learn(2, Skill::Panels)],
        tells: &[2],
        of: ORE,
    },
    // Bases
    Play {
        state: "1-4 6-8 10 19 20 22 24\nred 3 4 7 8 22 24\nblue 1 2 6 10 19 20\nbase 2 8\n\
            red rank2 3 22",
        middle: 2,
        commands: &[walk(3, 2), walk(22, 1)],
        tells: &[],
        of: NONE,
    },
    // Towers
    Play {
        state: "0-3 5-8 15 19 22 24\nturn 1 blue\nred 2 3 7 8 19 22 24\nblue 0 1 5 6 15\nbase 0 8\n\
            store 8 9 9\ntower 22\nhigh 7\nblue rank2 15\nblue rank3 1",
        middle: 2,
        commands: &[walk(15, 19), walk(1, 2), walk(1, 19)],
        tells: &[],
        of: NONE,
    },
    // Win and lose
    Play {
        state: "0-8 19 22 24\ngoal land 60 turns 3\nred 1-4 7 8 19 22 24\nblue 0 5 6\n\
            base 2\nred rank1 7",
        middle: 2,
        commands: &[Command::End, Command::End, Command::End],
        tells: &[2],
        of: NONE,
    },
    // Hold out: what stands there first keeps one of the two out.
    Play {
        state: "0-8 19 22 24\nsides red blue\nwave 2 blue rank1 1 6\nred 2-4 7 8 22 24\nblue 0 5\n\
            base 2 0\nred rank1 7",
        middle: 2,
        commands: &[walk(7, 6), Command::End, Command::End],
        tells: &[],
        of: NONE,
    },
];

/// The lesson of the first unit: a base sells it, and next turn it takes land.
const UNIT: Play = Play {
    state: "0-8 19 22 24\nallow unit\nred 2 8 19 22 24\nbase 2\nstore 2 9 9",
    middle: 2,
    commands: &[Command::Unit(22), Command::End, walk(22, 3)],
    tells: &[2],
    of: ORE,
};

/// What stands over a tile from a picture on, until the next command.
struct Tag {
    at: TileId,
    from: u32,
    /// Each a number and a sign.
    words: Vec<(String, &'static str)>,
}

/// One command, and what comes of it.
struct Turn {
    before: State,
    after: State,
    events: Vec<Event>,
    /// Who was not let in, where, and the rank he needs: None lets nobody in.
    refused: Option<(TileId, TileId, Option<Rank>)>,
    tags: Vec<Tag>,
    /// This land flashes.
    flash: Vec<TileId>,
}

impl Turn {
    fn new(before: State, command: Command, play: &Play) -> Result<Self, Refusal> {
        let mut new = Self {
            after: before.clone(),
            before,
            events: Vec::new(),
            refused: None,
            tags: Vec::new(),
            flash: Vec::new(),
        };
        match (apply(&new.before, command), command) {
            (Ok((after, events)), _) => (new.after, new.events) = (after, events),
            (Err(Refusal::Forbidden), Command::Move { from, to }) => {
                new.refused = Some((from, to, needs(&new.before, to, new.before.side)));
                if let Some(owner) = new.before.tiles[to].side {
                    let guards = |at: &&TileId| guard(&new.before, **at, owner).is_some();
                    let beside = neighbours(new.before.n, to).iter().filter(guards).copied();
                    new.flash = beside.chain([to]).collect();
                }
            }
            (Err(refusal), _) => return Err(refusal),
        }
        new.tell(command, play);
        Ok(new)
    }

    fn tell(&mut self, command: Command, play: &Play) {
        let side = self.before.side;
        let spoken = |change: Store| {
            let all = [("energy", change.energy), ("ore", change.ore)];
            let told = all.into_iter().filter(|(sign, number)| *number != 0 && play.of.contains(sign));
            told.map(|(sign, number)| (signed(number), sign)).collect::<Vec<_>>()
        };
        let (at, from) = match command {
            Command::End => {
                let held = self.after.streak[side as usize];
                if held > self.before.streak[side as usize] {
                    self.flash = realms(&self.after)
                        .into_iter()
                        .filter(|realm| realm.side == side)
                        .flat_map(|realm| realm.tiles)
                        .collect();
                    let words = vec![(held.to_string(), "goal")];
                    self.tags.extend(play.tells.iter().map(|at| Tag {
                        at: *at,
                        from: 0,
                        words: words.clone(),
                    }));
                    return;
                }
                let dark = |at: TileId| {
                    self.events.iter().any(|e| matches!(e, Event::Dark { at: on, .. } if *on == at))
                };
                let tag = |at: &TileId| {
                    let out = vec![(String::new(), "energy-out")];
                    Tag {
                        at: *at,
                        from: 0,
                        words: if dark(*at) { out } else { spoken(gives(&self.before, *at)) },
                    }
                };
                self.tags.extend(play.tells.iter().map(tag));
                return;
            }
            Command::Move { to, .. } => (to, ARRIVED),
            Command::Learn(base, skill) => {
                let mut words = vec![(String::new(), drawing(skill))];
                if play.tells.contains(&base) {
                    words.extend(spoken(self.change()));
                }
                self.tags.extend(play.tells.iter().map(|at| Tag { at: *at, from: 0, words: words.clone() }));
                return;
            }
            Command::Again(at) | Command::Barter(at) => (at, 0),
            // A price is spoken of only where all is about ore.
            Command::Drill(at) | Command::Unit(at) if play.of == ORE => (at, 0),
            _ => return,
        };
        if play.tells.contains(&at) {
            self.tags.push(Tag { at, from, words: spoken(self.change()) });
        }
    }

    /// What the stores of all have more now.
    fn change(&self) -> Store {
        let mut change = Store::default();
        self.after.stores.values().for_each(|store| change += *store);
        self.before.stores.values().for_each(|store| change -= *store);
        change
    }

    fn motion(&self) -> Motion {
        Motion::new(&self.before, &self.after, &self.events, false)
    }

    /// The last picture in which something moves.
    fn long(&self) -> u32 {
        let signs = self.tags.iter().map(|tag| tag.from + 5).max().unwrap_or(0);
        let moves = if self.refused.is_some() {
            BOUNCE.len()
        } else {
            (self.motion().long() * BEAT).round() as usize
        };
        signs.max(moves as u32).max(if self.flash.is_empty() { 0 } else { FLASH }).min(LAST)
    }

    /// A picture of it on the stage.
    fn show(&self, stage: &mut Stage, beat: u32) {
        let mut marks = Marks::default();
        let start = if self.refused.is_some() { EDGE } else { 0 };
        if (start..start + FLASH).contains(&beat) {
            marks.flash.clone_from(&self.flash);
        }
        let Some((from, to, _)) = self.refused else {
            let mut motion = self.motion();
            // One that takes longer than a command goes faster.
            motion.step(f64::from(beat) / BEAT * (motion.long() * BEAT / f64::from(LAST)).max(1.));
            return motion.show(stage, &marks);
        };
        let mut state = self.before.clone();
        match (BOUNCE.get(beat as usize), state.tiles[from].unit) {
            (Some(share), Some(unit)) => {
                state.tiles[from].unit = None;
                let walk = Move::Walk {
                    way: vec![from, to],
                    rank: unit.rank as u8,
                    picture: beat as u8,
                    goes: Goes::Back(*share),
                };
                stage.play(&state, &marks, vec![walk]);
            }
            _ => stage.show(&state, &marks),
        }
    }
}

/// What a tile gives and takes at the end of a turn. Of a tile with a unit only the unit is spoken of.
fn gives(state: &State, at: TileId) -> Store {
    let tile = state.tiles[at];
    if let Some(unit) = tile.unit {
        let mut store = Store::default();
        store -= unit.rank.upkeep();
        return store;
    }
    match (tile.cover, tile.side) {
        (Cover::Drill, Some(side)) => Store { ore: drill_gives(state, side), energy: -DRILL_EATS },
        (cover, Some(side)) => yields(state, side, cover),
        (cover, None) => income(cover),
    }
}

/// A command and a picture of it. None: before the first one.
type Moment = Option<(usize, u32)>;

/// A scene that plays by itself. Ask it for [`Shown::step`] with the place it has in the picture, then for
/// [`Shown::draw`] if anything is new.
pub(crate) struct Shown {
    turns: Vec<Turn>,
    stage: Stage,
    /// Where it lies in the picture, and whether it stands still at its last moment.
    place: [i32; 4],
    still: bool,
    time: f64,
    now: Moment,
    /// Each is painted once: it comes again with every round.
    pictures: HashMap<Moment, Picture>,
}

impl Shown {
    /// What a skill does.
    pub fn skill(skill: Skill) -> Self {
        Self::of(&SKILLS[skill as usize])
    }

    /// A page of the guide, from 0, in the order of `docs/play.md`.
    pub fn page(page: usize) -> Self {
        Self::of(&PAGES[page])
    }

    /// A base sells a unit.
    pub fn unit() -> Self {
        Self::of(&UNIT)
    }

    fn of(play: &Play) -> Self {
        let first: State =
            format!("planet {SIZE}\n{HEAD}{}", play.state).parse().expect("a scene can be read");
        let mut turns: Vec<Turn> = Vec::new();
        for command in play.commands {
            let before = turns.last().map_or(&first, |turn| &turn.after).clone();
            turns.push(Turn::new(before, *command, play).expect("a scene keeps the rules"));
        }
        Self {
            turns,
            stage: around(&first, play.middle),
            place: [0; 4],
            still: false,
            time: 0.,
            now: None,
            pictures: HashMap::new(),
        }
    }

    /// Goes on by some seconds. `place`: left, top, width, height. True if there is a new picture.
    pub fn step(&mut self, seconds: f64, place: [i32; 4], still: bool) -> bool {
        self.time = (self.time + seconds) % (BEFORE + STEP * self.turns.len() as f64 + AFTER);
        let now = if still { self.last() } else { self.moment() };
        if self.place[2..] != place[2..] {
            self.pictures.clear();
        }
        let same = self.place == place && self.now == now && self.pictures.contains_key(&now);
        (self.place, self.still, self.now) = (place, still, now);
        if !self.pictures.contains_key(&now) {
            let picture = self.paint();
            self.pictures.insert(now, picture);
        }
        !same
    }

    /// Copies it into the picture.
    pub fn draw(&self, picture: &mut Picture) {
        let [x, y, width, _] = self.place;
        for (i, tone) in self.pictures.get(&self.now).iter().flat_map(|shown| &shown.tones).enumerate() {
            picture.set(x + i as i32 % width, y + i as i32 / width, *tone);
        }
    }

    /// Seconds until the next picture; none if it stands still.
    pub fn next(&self) -> Option<f64> {
        if self.still {
            return None;
        }
        let start = |turn: usize| BEFORE + STEP * turn as f64;
        let at = match self.now {
            None => start(0),
            Some((turn, beat)) if beat < self.turns[turn].long() => start(turn) + f64::from(beat + 1) / BEAT,
            Some((turn, _)) if turn + 1 < self.turns.len() => start(turn + 1),
            _ => start(self.turns.len()) + AFTER,
        };
        Some((at - self.time).max(0.))
    }

    fn last(&self) -> Moment {
        Some((self.turns.len() - 1, LAST))
    }

    fn moment(&self) -> Moment {
        let time = self.time - BEFORE + 1e-6;
        if time < 0. {
            return None;
        }
        let turn = ((time / STEP) as usize).min(self.turns.len() - 1);
        let beat = ((time - STEP * turn as f64) * BEAT) as u32;
        Some((turn, if beat < self.turns[turn].long() { beat } else { LAST }))
    }

    fn paint(&mut self) -> Picture {
        let [_, _, width, height] = self.place;
        // What matters lies in the middle and below it.
        let below = f64::from(height) * 0.24;
        let frame = Frame { width: width as usize, height: height as usize, above: 0., below, point: 1.5 };
        self.stage.aside(0., near(frame));
        match self.now {
            None => self.stage.show(&self.turns[0].before, &Marks::default()),
            Some((turn, beat)) => self.turns[turn].show(&mut self.stage, beat),
        }
        self.stage.step(0., Room { x: 0, y: 0, frame }, true);
        let mut picture = Picture::new(frame.width, frame.height, Tone::Glacier);
        self.stage.draw(&mut picture);
        if let Some((turn, beat)) = self.now {
            self.signs(&mut picture, &self.turns[turn], beat);
        }
        picture
    }

    fn signs(&self, picture: &mut Picture, turn: &Turn, beat: u32) {
        let hop = |from: u32| if beat < LAST { motion::hop(beat - from, 0) } else { 0 };
        for tag in turn.tags.iter().filter(|tag| tag.from <= beat) {
            if let Some([x, y]) = self.stage.top(tag.at) {
                plate(picture, &tag.words, [x, y - ABOVE - hop(tag.from)]);
            }
        }
        if let Some((_, to, rank)) = turn.refused.filter(|_| beat >= EDGE)
            && let Some([x, y]) = self.stage.at(to, 0.)
        {
            // By its name too: two bars alone are read as a pause.
            let needs = match rank {
                Some(rank) => (word!("name.rank", rank = rank as u8), signs::rank(rank)),
                None => (word!("guarded.nobody").into(), "high-tower"),
            };
            plate(picture, &[needs], [x, y + HIGH / 2 - hop(EDGE)]);
        }
    }
}

/// Numbers and signs on a plate. `x` is the middle, `y` the lower edge.
fn plate(picture: &mut Picture, words: &[(String, &'static str)], [x, y]: [i32; 2]) {
    let parts = || words.iter().filter_map(|(word, sign)| Some((word, Sheet::Signs.sprite(sign)?)));
    let gap = |word: &str| if word.is_empty() { 0 } else { text::width(word, false) + 2 };
    let wide: i32 = parts().map(|(word, sign)| gap(word) + sign.width + 4).sum::<i32>() + 2;
    if wide == 2 {
        return;
    }
    let left = (x - wide / 2).clamp(1, (picture.width as i32 - wide - 1).max(1));
    let top = (y - HIGH).max(1);
    framed(picture, [left, top, wide, HIGH], Tone::Snow, Tone::Night);
    let mut x = left + 3;
    for (word, sign) in parts() {
        text::line(picture, word, x, top + 3, false, Tone::Night);
        x += gap(word);
        sign.draw(picture, x, top + (HIGH - sign.height) / 2, Paint::default());
        x += sign.width + 4;
    }
}

/// The planet with this tile in the middle. A match opens on red's base with the rival's above it, so for the way it
/// lies one of each stands there.
fn around(state: &State, middle: TileId) -> Stage {
    let mut lies = state.clone();
    for tile in &mut lies.tiles {
        (tile.side, tile.cover, tile.unit) = (None, Cover::Empty, None);
    }
    for (at, side) in [(middle, Side::Red), (neighbours(state.n, middle)[0], Side::Blue)] {
        (lies.tiles[at].side, lies.tiles[at].cover) = (Some(side), Cover::Base);
    }
    Stage::new(&lies)
}

/// How near the camera comes, from 0 to 1, for the tiles around the middle to fit in.
fn near(frame: Frame) -> f64 {
    let side = frame.width.min(frame.height);
    let wanted = side as f64 / WIDE[usize::from(side < SMALL)];
    let scale = |zoom| Camera::new(View { zoom, ..View::default() }, radius(SIZE) as f32, frame, None).scale;
    let steps = (0..=100).map(|step| f64::from(step) / 100.);
    steps.into_iter().rfind(|zoom| f64::from(scale(*zoom)) <= wanted).unwrap_or(0.)
}

/// All of them side by side, each at its first and its last moment.
fn all(picture: &mut Picture) {
    let (width, height) = (picture.width as i32, picture.height as i32);
    let beside = if width < height { 2 } else { 4 };
    let shown = Skill::ALL.map(Shown::skill).into_iter().chain((0..PAGES.len()).map(Shown::page));
    let high = height / (SKILLS.len() + PAGES.len()).div_ceil(beside as usize) as i32;
    for (i, mut shown) in shown.enumerate() {
        let (i, wide) = (i as i32, width / beside / 2);
        for (k, still) in [(0, false), (1, true)] {
            shown.step(0., [(i % beside * 2 + k) * wide, i / beside * high, wide - 1, high - 1], still);
            shown.draw(picture);
        }
    }
}

/// One of them in a plate, as large as the skills have it.
struct One(Shown);

impl Place for One {
    fn input(&mut self, _shared: &mut Shared, _input: Input) {}

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> place::Frame {
        let (x, y) = (picture.width as i32 / 2 - 56, picture.height as i32 / 2 - 53);
        let fresh = self.0.step(seconds, [x, y, 112, 106], shared.still) || shared.stale;
        if fresh {
            picture.clear(Tone::Glacier);
            self.0.draw(picture);
        }
        place::Frame { fresh, next: self.0.next(), go: None }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}

pub(crate) const SCENES: &[Scene] = &[
    ("shown", || Box::new(place::Still(all))),
    ("shown-crossing", || Box::new(One(Shown::skill(Skill::Crossing)))),
    ("shown-unit", || Box::new(One(Shown::unit()))),
    ("shown-harvest", || Box::new(One(Shown::skill(Skill::Harvest)))),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn plays() -> impl Iterator<Item = &'static Play> {
        SKILLS.iter().chain(&PAGES).chain([&UNIT])
    }

    #[test]
    fn each_scene_plays_to_its_end_by_the_rules() {
        let stops = |play: &Play| -> Vec<Option<Option<Rank>>> {
            Shown::of(play).turns.iter().map(|turn| turn.refused.map(|(_, _, rank)| rank)).collect()
        };
        let (three, nobody) = (Some(Some(Rank::Three)), Some(None));
        for (skill, play) in Skill::ALL.into_iter().zip(&SKILLS) {
            let expected = match skill {
                Skill::Tower => vec![None, None, three],
                Skill::High => vec![None, None, nobody],
                _ => vec![None; play.commands.len()],
            };
            assert_eq!(stops(play), expected, "{skill}");
        }
        for (page, play) in PAGES.iter().enumerate() {
            let expected =
                if page == 6 { vec![three, nobody, None] } else { vec![None; play.commands.len()] };
            assert_eq!(stops(play), expected, "page {page}");
        }
        for (i, play) in plays().enumerate() {
            let shown = Shown::of(play);
            let last = &shown.turns[shown.turns.len() - 1].after;
            assert!(
                shown.turns.len() <= 3 && last.tiles.iter().filter(|tile| tile.land).count() <= 12,
                "{i}"
            );
            assert_eq!(last.winner.is_some(), i == 27, "only the last page is won: {i}");
        }
    }

    #[test]
    fn it_stands_still_and_begins_again() {
        const PLACE: [i32; 4] = [0, 0, 112, 106];
        let mut shown = Shown::skill(Skill::Tower);
        assert!(shown.step(0., PLACE, false));
        let (mut time, mut waits) = (0., Vec::new());
        while time < 4. - 1e-3 {
            let wait = shown.next().unwrap();
            assert!(!shown.step(wait / 2., PLACE, false), "nothing new before it is asked for");
            assert!(shown.step(wait / 2., PLACE, false));
            waits.push(wait);
            time += wait;
        }
        assert!((time - 4.).abs() < 1e-3 && shown.now.is_none(), "three commands and the rest: {time}");
        assert!(waits[0] == BEFORE && waits[waits.len() - 1] >= AFTER);
        assert!(shown.step(0., PLACE, true), "less motion: its last moment");
        assert_eq!((shown.now, shown.next()), (shown.last(), None));
        assert!(!shown.step(9., PLACE, true));
    }
}
