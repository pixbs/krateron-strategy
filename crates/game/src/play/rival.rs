//! The rival's turn: the planet turns to each move that touches the player, and none of them takes long.

use std::cmp::Ordering;

use kit::sprite::Paint;
use kit::{Picture, Tone};
use planet::build::marks::Marks;
use rules::{
    Command, Event, Goal, Level, Logic, RIVAL_WINS, Rank, Rival, Side, Skill, State, TileId, Unit, campaign,
    gate,
};

use super::hand;
use super::hud::Zones;
use super::lost::Loss;
use super::midway::Comes;
use super::motion::Motion;
use super::skills;
use super::stage::{Stage, Tap};
use super::{Play, fog};
use crate::match_::{Ahead, Match, PLAYER};
use crate::place::{Frame, Place, Shared};
use crate::scenes::Scene;
use crate::sound::{Ear, Sound};
use crate::{Control, Input};

/// Seconds for a move, and for all moves of a side; a little less than the 8 that are promised, for the last picture.
const MOVE: f64 = 0.9;
const TURN: f64 = 7.7;
/// A tap makes it so many times as fast.
const FASTER: f64 = 3.0;
/// The most stones of a way, so many pixels apart at least, and the seconds from one to the next. With less motion the way lies there whole.
pub(super) const STONES: usize = 12;
const APART: f64 = 8.0;
const STONE: f64 = 0.025;
const WHOLE: f64 = 0.6;
/// The planet has turned so long after a move began on it. What is taken falls apart right after that.
const TURNED: f64 = 0.25;
/// So wide is the edge, and it grows by one so many times a second.
const EDGE: i32 = 4;
const GROWS: f64 = 12.0;

/// One move on the screen, or some that do not touch the player.
struct Step {
    motion: Motion,
    /// Commands of the rival it stands for.
    count: usize,
    /// From where to where a unit goes, through a gate from tower to tower.
    way: Option<[TileId; 2]>,
    /// What he learnt.
    learnt: Option<Skill>,
    /// What the planet turns to: the first of these lists that fits in.
    look: Vec<Vec<TileId>>,
    /// Seconds before the first picture of the motion.
    lead: f64,
    long: f64,
    sounds: Vec<Sound>,
    /// How fast its time runs, and its time.
    rate: f64,
    time: f64,
    shown: bool,
}

/// The player looks on.
#[derive(Default)]
pub(crate) struct Watch {
    side: Option<Side>,
    /// Seconds since this side began, and since the first one did.
    time: f64,
    edge: f64,
    step: Option<Step>,
    fast: bool,
    /// The player has turned the planet: it stays with him until his own turn.
    free: bool,
    down: bool,
    ear: Ear,
    /// This side was heard to begin. It is not if there is nothing to see.
    announced: bool,
    /// What happened midway when his turn ended: the player sees it in his own.
    pub comes: Option<Comes>,
    /// Due now.
    pub sounds: Vec<Sound>,
}

impl Watch {
    /// The movement that is on the planet now.
    pub fn motion(&self) -> Option<&Motion> {
        self.step.as_ref().filter(|step| step.shown).map(|step| &step.motion)
    }

    /// A touch that went to the planet, and the tap it was.
    pub fn touch(&mut self, stage: &mut Stage, input: Input, tap: Option<Tap>) {
        match input {
            Input::Press { .. } => self.down = true,
            Input::Release { .. } if tap.is_some() => self.hurry(stage),
            Input::Release { .. } => self.free |= self.down,
            Input::Wheel { .. } | Input::Slide { .. } | Input::Key(_) => self.free = true,
            _ => {}
        }
    }

    pub fn hurry(&mut self, stage: &mut Stage) {
        if !self.fast {
            self.fast = true;
            if let Some(step) = &mut self.step {
                step.rate *= FASTER;
            }
        }
        self.look(stage);
    }

    fn look(&self, stage: &mut Stage) {
        if let Some(step) = self.step.as_ref().filter(|step| !self.free && !step.look.is_empty()) {
            let left = (step.lead + TURNED - step.time).max(0.01) / step.rate;
            stage.follow(&step.look, left);
        }
    }

    /// Goes on by some seconds: one more command is chosen, and what was chosen is shown. After the last one the planet
    /// goes back. `speed`: 1 to 3, and whether the planet turns to his moves: the settings.
    pub fn step(
        &mut self,
        game: &mut Match,
        stage: &mut Stage,
        seconds: f64,
        (speed, follow): (u8, bool),
        still: bool,
    ) {
        self.free |= !follow;
        self.go(game, stage, seconds, speed, still);
        if follow && game.state().side == PLAYER && game.winner().is_none() {
            let of = |loss: Loss| loss.tiles(game.lost());
            stage.go_back(&[of(Loss::Bases), of(Loss::Units), of(Loss::Land)].concat());
        }
    }

    fn go(&mut self, game: &mut Match, stage: &mut Stage, seconds: f64, speed: u8, still: bool) {
        // After a pause it goes on where it stood.
        let seconds = seconds.min(0.1);
        game.think();
        self.edge += seconds;
        if self.side != Some(game.state().side) {
            (self.side, self.time, self.step) = (Some(game.state().side), 0.0, None);
            self.announced = false;
            stage.next_side();
            self.ear = Ear::default();
        }
        self.time += seconds;
        // The match may have begun anew behind the pause.
        if self.step.as_ref().is_some_and(|step| step.count > game.ahead().len()) {
            self.step = None;
        }
        if self.step.is_none() {
            self.begin(game, stage, speed, still);
        }
        let Some(step) = &mut self.step else { return };
        step.time += seconds * step.rate;
        let over = step.time >= step.long - 1e-6;
        let before = (step.time - seconds * step.rate - step.lead).max(0.0);
        let new = step.motion.step(if over { step.long } else { (step.time - step.lead).max(0.0) - before });
        if new || over || (step.time >= step.lead && !step.shown) {
            step.shown = true;
            self.sounds.append(&mut step.sounds);
            step.motion.show(stage, &Marks::default());
        }
        if over {
            (0..step.count).for_each(|_| self.obey(game));
            self.step = None;
        }
    }

    /// His next command is carried out.
    fn obey(&mut self, game: &mut Match) {
        if let Some(Ahead { events, next, .. }) =
            game.ahead().front().filter(|first| first.next.side == PLAYER)
        {
            self.comes = Comes::cut(game.state(), next, &mut events.clone());
        }
        game.rival();
    }

    fn begin(&mut self, game: &mut Match, stage: &mut Stage, speed: u8, still: bool) {
        // What nobody can see takes no time, but a whole turn in the fog is no flash of night.
        let fog = game.state().fog.is_some();
        while let Some(first) = game.ahead().front().filter(|first| !seen(first)) {
            if fog && first.command == Command::End && self.time < fog::HOLDS {
                return;
            }
            self.obey(game);
        }
        // The planet turns for the next move too. In fog that may be far off.
        let mut more = if fog { 2 } else { usize::MAX };
        while more > 0 && game.ahead().iter().filter(|ahead| seen(ahead)).count() == 1 && game.think() {
            more -= 1;
        }
        let quiet: Vec<bool> = {
            let states = std::iter::once(game.state()).chain(game.ahead().iter().map(|ahead| &ahead.next));
            let seen = states.zip(game.ahead()).filter(|(_, ahead)| seen(ahead));
            seen.map(|(before, ahead)| touched(before, ahead).is_empty()).collect()
        };
        if quiet.is_empty() {
            return;
        }
        let slot = MOVE / f64::from(speed) / if self.fast { FASTER } else { 1.0 };
        let left = (TURN - self.time).max(0.0);
        let together = quiet.len() as f64 * slot > left && quiet[0];
        let count = if together { quiet.iter().take_while(|quiet| **quiet).count() } else { 1 };
        let groups = 1 + quiet.windows(2).filter(|pair| !(pair[0] && pair[1])).count();
        let steps = if quiet.len() as f64 * slot > left { groups } else { quiet.len() };
        let slot = slot.min(left / steps as f64).max(0.02);
        let (first, last) = (&game.ahead()[0], &game.ahead()[count - 1]);
        let side = game.state().side;
        let way = moved(first).filter(|_| count == 1);
        let way = way.map(|[from, to]| gate(game.state(), from, to, side).unwrap_or([from, to]));
        let learnt = match first.command {
            Command::Learn(_, skill) if count == 1 => Some(skill),
            _ => None,
        };
        let events: Vec<Event> =
            game.ahead().iter().take(count).flat_map(|ahead| his(ahead).to_vec()).collect();
        let sounds = self.ear.hear(&events);
        if !std::mem::replace(&mut self.announced, true) {
            self.sounds.push(Sound::Rival);
        }
        let before = if count > 1 { &game.ahead()[count - 2].next } else { game.state() };
        let comes = Comes::cut(before, &last.next, &mut last.events.clone());
        let comes = comes.filter(|_| last.next.side == PLAYER);
        let after = comes.as_ref().map_or(&last.next, Comes::between);
        let motion = Motion::new(game.state(), after, &events, still || count > 1);
        let lead = match way {
            Some(_) if still => WHOLE,
            Some(_) => STONE * STONES as f64,
            None if count > 1 => 0.0,
            None => TURNED,
        };
        let natural = lead + motion.long();
        let rate = (natural / slot).max(1.0);
        // Quick moves: the planet would jump about if it turned for each of them.
        let more = (MOVE / slot).ceil() as usize - 1;
        let look = lists(game, count, more.max(1));
        let long = natural.max(slot * rate);
        self.step = Some(Step {
            motion,
            count,
            way,
            learnt,
            look,
            lead,
            long,
            sounds,
            rate,
            time: 0.0,
            shown: false,
        });
        self.look(stage);
    }

    /// The way of a unit, over the planet.
    pub fn draw_way(&self, picture: &mut Picture, stage: &Stage) {
        let (Some(step), Some(side)) = (&self.step, self.side) else { return };
        let Some(ends) = step.way else { return };
        let laid = if step.lead == WHOLE { STONES } else { (step.time / STONE) as usize + 1 };
        way(picture, stage, side, ends, laid);
    }

    /// In the middle below the sign of what he learns now: on his edge, or upright on the plate, whose upper edge is
    /// `plate`.
    pub fn draw_learnt(&self, picture: &mut Picture, zones: &Zones, plate: i32) {
        let (Some(side), Some(skill)) = (self.side, self.step.as_ref().and_then(|step| step.learnt)) else {
            return;
        };
        let sign = zones.sign(skills::drawing(skill));
        let low = if zones.upright { plate } else { zones.height - zones.bottom };
        let (width, height) = (sign.width + 10, EDGE + sign.height + 8);
        let (x, y) = ((zones.width - width) / 2, low - height);
        picture.fill(x, y, width, height, Tone::Night);
        picture.fill(x + 1, y + 1, width - 2, sign.height + 6, Tone::Snow);
        picture.fill(x + 1, y + sign.height + 8, width - 2, EDGE, Tone::side(side as u8));
        sign.draw(picture, x + 5, y + 5, Paint::default());
    }

    /// The edge of the screen belongs to the side whose turn it is. Its cuts come again every 52 pixels.
    pub fn draw_edge(&self, picture: &mut Picture, still: bool) {
        let Some(side) = self.side else { return };
        let wide = if still { EDGE } else { ((self.edge * GROWS) as i32).min(EDGE) };
        let cuts = side as i32;
        let cut = |along: i32| {
            let from = along % 52 - 26 + 2 * cuts;
            (0..4 * cuts).contains(&from) && from % 4 < 2
        };
        let (width, height) = (picture.width as i32, picture.height as i32);
        for y in 0..height {
            let beside = y.min(height - 1 - y);
            // Only the edge is walked over, not the picture.
            let ends = if beside > wide { wide + 1 } else { width - width / 2 };
            for x in (0..ends).chain(width - ends..width) {
                let across = x.min(width - 1 - x);
                let (deep, along) = match across.cmp(&beside) {
                    Ordering::Less => (across, y),
                    _ => (beside, x),
                };
                if deep <= wide {
                    let night = deep == wide || cut(along);
                    picture.set(x, y, if night { Tone::Night } else { Tone::side(side as u8) });
                }
            }
        }
    }
}

/// The planet shows it, or the edge. In fog what he learns is told only if the player has met him: R-FOG-05.
fn seen(ahead: &Ahead) -> bool {
    let knows = |skill| ahead.next.learnt[ahead.next.side as usize].contains(skill);
    let learns = matches!(&ahead.command, Command::Learn(_, skill) if knows(skill));
    learns || !places(his(ahead)).is_empty()
}

/// From where to where a unit goes, as far as it is seen.
fn moved(ahead: &Ahead) -> Option<[TileId; 2]> {
    ahead.events.iter().find_map(|event| match event {
        Event::Moved { from, to, .. } => Some([*from, *to]),
        _ => None,
    })
}

/// Stones from one tile to another in the colour of a side, `laid` of them at most.
pub(super) fn way(picture: &mut Picture, stage: &Stage, side: Side, ends: [TileId; 2], laid: usize) {
    let ends = ends.map(|at| stage.at(at, 1.0).zip(stage.at(at, 27.0)));
    let [Some((from, high_from)), Some((to, high_to))] = ends else { return };
    let far = f64::from(to[0] - from[0]).hypot(f64::from(to[1] - from[1]));
    let stones = ((far / APART) as usize).clamp(2, STONES);
    for k in 1..=laid.min(stones) {
        let t = k as f64 / (stones + 1) as f64;
        let [x, y] = [0, 1].map(|i| {
            let between = |a: [i32; 2], b: [i32; 2]| f64::from(a[i]) + f64::from(b[i] - a[i]) * t;
            let (low, high) = (between(from, to), between(high_from, high_to));
            (low + (high - low) * t * (1.0 - t) + 0.5).floor() as i32
        });
        stone(picture, [x, y], side);
    }
}

/// The same along these tiles, on the ground.
pub(super) fn trail(picture: &mut Picture, stage: &Stage, state: &State, side: Side, way: &[TileId]) {
    let spot = |at: &TileId| stage.at(*at, 0.5).map(|spot| spot.map(f64::from));
    let spots: Vec<_> = way.iter().filter_map(spot).collect();
    // Among the heads of a squad nobody finds a stone.
    let squads: Vec<_> = way.iter().filter(|at| state.tiles[**at].unit.is_some()).filter_map(spot).collect();
    let mut left = APART;
    for ends in spots.windows(2) {
        let [a, b] = [ends[0], ends[1]];
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        while left < long {
            let [x, y] = [0, 1].map(|i| a[i] + (b[i] - a[i]) * left / long);
            if squads.iter().all(|squad| (squad[0] - x).hypot(squad[1] - y) >= 2.0 * APART) {
                stone(picture, [x, y].map(|v| v.round() as i32), side);
            }
            left += APART;
        }
        left -= long;
    }
}

pub(super) fn stone(picture: &mut Picture, [x, y]: [i32; 2], side: Side) {
    picture.fill(x - 2, y - 2, 5, 5, Tone::Night);
    picture.fill(x - 1, y - 1, 3, 3, Tone::side(side as u8));
}

/// What comes of a command in his own turn. What happens midway when it ends is seen in the turn of the player.
fn his(ahead: &Ahead) -> &[Event] {
    let midway = ahead.events.iter().position(|event| matches!(event, Event::Midway { .. }));
    &ahead.events[..midway.filter(|_| ahead.next.side == PLAYER).unwrap_or(ahead.events.len())]
}

/// Where events are seen.
pub(super) fn places(events: &[Event]) -> Vec<TileId> {
    let mut places = Vec::new();
    for event in events {
        match *event {
            Event::Taken { at, .. }
            | Event::Moved { to: at, .. }
            | Event::Claimed { at, .. }
            | Event::Cleared { at, .. }
            | Event::BaseTaken { at, .. }
            | Event::BaseMoved { to: at, .. }
            | Event::BaseFounded { at, .. }
            | Event::Joined { gone: at, .. }
            | Event::Made { at, .. }
            | Event::Ranked { at, .. }
            | Event::Dark { at, .. }
            | Event::Spread { to: at, .. } => places.push(at),
            Event::Fell { ref tiles, .. } => places.extend(tiles),
            Event::Idle { .. }
            | Event::Income { .. }
            | Event::Turn { .. }
            | Event::Won { .. }
            | Event::Midway { .. } => {}
        }
    }
    places
}

/// Tiles of the player that a command changes.
fn touched(before: &State, ahead: &Ahead) -> Vec<TileId> {
    places(his(ahead)).into_iter().filter(|at| before.tiles[*at].side == Some(PLAYER)).collect()
}

/// What the player has to see of the next `count` commands: with the `more` moves after them, with ever fewer of these,
/// alone, and at least the end of it.
fn lists(game: &Match, count: usize, more: usize) -> Vec<Vec<TileId>> {
    let before = std::iter::once(game.state()).chain(game.ahead().iter().map(|ahead| &ahead.next));
    let mut moves = before.zip(game.ahead()).map(|(state, ahead)| (look(state, ahead), ahead));
    let ends: Vec<TileId> = moves.by_ref().take(count).flat_map(|(look, _)| look).collect();
    let from = |ahead: &Ahead| moved(ahead).map(|[from, _]| from);
    let mut lists = vec![ends.clone()];
    lists.push(ends.into_iter().chain(from(&game.ahead()[0]).filter(|_| count == 1)).collect());
    for (look, ahead) in moves.filter(|(_, ahead)| seen(ahead)).take(more) {
        let last = lists[lists.len() - 1].clone();
        lists.push(last.into_iter().chain(look).chain(from(ahead)).collect());
    }
    lists.retain(|list| !list.is_empty());
    lists.reverse();
    lists
}

/// What the player has to see of one of them.
fn look(before: &State, ahead: &Ahead) -> Vec<TileId> {
    let mut look = touched(before, ahead);
    if look.is_empty() {
        look = places(his(ahead));
    }
    look.sort_unstable();
    look.dedup();
    look
}

/// The rival who holds enough land and is nearest to the win, and in how many of his turns he has it.
pub(crate) fn counts(state: &State) -> Option<(Side, u32)> {
    let turns = if let Goal::Land { turns, .. } = state.goal { turns } else { RIVAL_WINS.1 };
    let left = |side: &Side| turns.saturating_sub(state.streak[*side as usize]);
    let rivals = state.sides.iter().filter(|side| **side != PLAYER && left(side) < turns);
    rivals.map(|side| (*side, left(side))).min_by_key(|(_, left)| *left)
}

/// A match in which blue has the turn. A still picture shows him when his way lies there and the tile is taken.
struct Moment {
    play: Play,
    begun: bool,
    /// Night still falls.
    dusk: bool,
}

impl Place for Moment {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        self.play.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        if self.dusk && !self.begun {
            let still = std::mem::take(&mut shared.still);
            (0..6).for_each(|_| _ = self.play.frame(shared, 0.05, picture));
            shared.still = still;
            self.begun = true;
            return Frame { fresh: true, next: Some(0.0), go: None };
        }
        if shared.still && !self.begun {
            for _ in 0..7 {
                self.play.frame(shared, 0.1, picture);
            }
        }
        self.begun = true;
        self.play.frame(shared, seconds, picture)
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.play.controls(shared)
    }
}

/// Blue has his turn, and nothing but an attack in mind.
pub(crate) fn attack(red: &str) -> Match {
    let blue = Rival { side: Side::Blue, hostility: 100, logic: Logic::Greedy };
    let mut first = hand::land(red);
    let strong = |unit: Unit| Unit { rank: Rank::Two, ..unit };
    first.tiles[87].unit = first.tiles[87].unit.map(strong);
    let level = Level { first, rivals: vec![blue], ..campaign().swap_remove(10) };
    let mut game = Match::start(&level);
    game.send(Command::End).expect("the turn can always end");
    game
}

/// Blue has his turn, and learns first of all.
pub(crate) fn learns() -> Match {
    let first = hand::land("red 6 38-42 63\nskills rank2 panels drill\nstore 35 6 5\nstore 40 5 7");
    let blue = Rival { side: Side::Blue, hostility: 0, logic: Logic::Random };
    let level = |id| Level { id, first: first.clone(), rivals: vec![blue], ..campaign().swap_remove(10) };
    let begun = |id| {
        let mut game = Match::start(&level(id));
        game.send(Command::End).expect("the turn can always end");
        game.think();
        matches!(game.ahead()[0].command, Command::Learn(..)).then_some(game)
    };
    (0..500).find_map(begun).expect("one of many rivals learns first")
}

fn moment(game: Match) -> Box<dyn Place> {
    Box::new(Moment { play: Play::scene(game), begun: false, dusk: false })
}

/// Yellow has his turn, and blue comes after him.
fn two() -> Match {
    let first = "planet 3\nland 2 3 5-9 15 34-43 66 68 73 87 88\nsides red yellow blue\nred 6 8 37 38 40-42\n\
                 yellow 2 3 5 7\nblue 15 34 35 68\nbase 3 34 40\nstore 3 5 5\nstore 34 5 5\nstore 40 5 7\n\
                 red rank1 38 41\nyellow rank2 5 7\nblue rank1 35";
    let rival = |side| Rival { side, hostility: 100, logic: Logic::Greedy };
    let first = first.parse().expect("a scene has a state that can be read");
    let rivals = vec![rival(Side::Yellow), rival(Side::Blue)];
    let mut game = Match::start(&Level { first, rivals, ..campaign().swap_remove(10) });
    game.send(Command::End).expect("the turn can always end");
    game
}

/// What red has when blue attacks.
const RED: &str = "red 6 38-42 63\nred rank1 38! 39!\npanels 41\nstore 40 5 7";

pub(crate) const SCENES: &[Scene] = &[
    ("rival", || moment(attack(RED))),
    ("rival-dusk", || Box::new(Moment { play: Play::scene(attack(RED)), begun: false, dusk: true })),
    ("rival-two", || moment(two())),
    ("skills-rival", || moment(learns())),
];
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;

    const FRAME: f64 = 1.0 / 20.0;

    /// A match on the screen of a phone while blue has his turn.
    struct Table {
        shared: Shared,
        play: Play,
        picture: Picture,
        seconds: f64,
    }

    impl Table {
        fn new(game: Match) -> Self {
            let mut shared = Shared::new(None);
            shared.screen =
                Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };
            let picture = shared.screen.picture();
            let play = Play::scene(game);
            Self { shared, play, picture, seconds: 0.0 }
        }

        fn frame(&mut self) {
            self.play.frame(&mut self.shared, FRAME, &mut self.picture);
            self.seconds += FRAME;
        }

        fn game(&self) -> &Match {
            self.shared.save.playing.as_ref().unwrap()
        }

        fn stage(&self) -> &Stage {
            self.play.stage.as_ref().unwrap()
        }

        fn runs(&self) -> bool {
            self.game().state().side != PLAYER
        }

        /// A finger goes down on the sky, so far to the right and up.
        fn finger(&mut self, far: f32) {
            let (id, x, y) = (1, 300.0, 700.0);
            self.play.input(&mut self.shared, Input::Press { id, x, y });
            self.play.input(&mut self.shared, Input::Move { id, x: x + far, y });
            self.play.input(&mut self.shared, Input::Release { id, x: x + far, y });
        }

        /// To the end of the turn.
        fn end(&mut self) {
            while self.runs() {
                self.frame();
            }
        }
    }

    /// Two halves of a planet. Along the border blue has units that take whatever stands there.
    fn war() -> Match {
        let blue = Rival { side: Side::Blue, hostility: 60, logic: Logic::Greedy };
        let text = "planet 4\nland 0-161\nsides red blue\nred 0-80\nblue 81-161\nbase 5 150\n\
            store 5 0 90\nstore 150 90 90\nred rank1 40 44 48 52 56 60 64 68 72 76 80\n\
            blue rank3 81-100\nblue rank2 101-125";
        let first = text.parse().expect("the state of the test can be read");
        let level = Level { first, rivals: vec![blue], ..campaign().swap_remove(10) };
        let mut game = Match::start(&level);
        game.send(Command::End).unwrap();
        game
    }

    /// The same turn without a screen: how many commands, and the state after it.
    fn plain(mut game: Match) -> (usize, State) {
        let mut count = 0;
        while game.rival().is_some() {
            count += 1;
        }
        (count, game.state().clone())
    }

    #[test]
    fn a_long_turn_takes_8_seconds_and_every_loss_is_in_sight() {
        let (count, end) = plain(war());
        assert!(count >= 40, "{count} commands");
        let mut table = Table::new(war());
        table.frame();
        // Units that went dark with the player's own end do not count.
        let losses = |table: &Table| [&table.game().lost().units[..], &table.game().lost().land].concat();
        let own = losses(&table).len();
        let mut seen = own;
        while table.runs() {
            let before = losses(&table);
            table.frame();
            let after = losses(&table);
            for at in after.into_iter().filter(|at| !before.contains(at)) {
                let place = table.play.stage.as_ref().unwrap().at(at, 0.0);
                let free = |[x, y]: [i32; 2]| (0..260).contains(&x) && (52..460).contains(&y);
                assert!(place.is_some_and(free), "{at} lies at {place:?} after {} s", table.seconds);
                seen += 1;
            }
        }
        let seen = seen - own;
        assert!(seen > 10, "{seen} losses");
        assert!(table.seconds <= 8.0, "{} seconds", table.seconds);
        assert_eq!(*table.game().state(), end);
    }

    #[test]
    fn a_turn_goes_on_after_the_game_was_away() {
        let (_, end) = plain(war());
        let mut table = Table::new(war());
        (0..60).for_each(|_| table.frame());
        let text = table.shared.save.to_string();
        // Long away, then back where it stood.
        table.play.frame(&mut table.shared, 600.0, &mut table.picture);
        assert!(table.runs());
        table.end();
        assert_eq!(*table.game().state(), end);
        // The kept text knows nothing of the open turn, so all of it comes again.
        assert!(!text.contains("move"));
    }

    #[test]
    fn a_tap_is_faster_and_a_drag_keeps_the_planet() {
        let turn = || attack("red 6 38-42 63\nred rank1 38 39 63\npanels 41\nstore 40 5 7");
        let (mut plain, mut tapped) = (Table::new(turn()), Table::new(turn()));
        [&mut plain, &mut tapped].into_iter().for_each(Table::frame);
        tapped.finger(0.0);
        [&mut plain, &mut tapped].into_iter().for_each(Table::end);
        assert!(tapped.seconds < plain.seconds * 0.6, "{} and {}", tapped.seconds, plain.seconds);
        let mut dragged = Table::new(war());
        dragged.frame();
        dragged.shared.still = true;
        dragged.finger(120.0);
        // the first picture after a turn may be left out
        (0..2).for_each(|_| dragged.frame());
        let place = |table: &Table| table.play.stage.as_ref().unwrap().at(40, 0.0);
        let before = place(&dragged);
        while dragged.runs() {
            dragged.frame();
            assert!(!dragged.runs() || place(&dragged) == before);
        }
    }

    #[test]
    fn the_camera_shows_this_move_and_the_next_and_goes_back() {
        let mut table = Table::new(attack("red 6 38-42 63\nred rank1 38 39 63\npanels 41\nstore 40 5 7"));
        table.play.frame(&mut table.shared, 0.0, &mut table.picture);
        let left = table.stage().view();
        let free = |[x, y]: [i32; 2]| (0..260).contains(&x) && (52..460).contains(&y);
        while table.runs() {
            table.frame();
            let step = table.play.watch.as_ref().and_then(|watch| watch.step.as_ref());
            let there = step.filter(|step| step.time > step.lead + TURNED + FRAME);
            for at in there.map_or(Vec::new(), |step| step.look[0].clone()) {
                assert!(table.stage().at(at, 0.0).is_some_and(free), "{at} after {} s", table.seconds);
            }
        }
        (0..40).for_each(|_| table.frame());
        let lost = table.game().lost();
        assert!(!lost.units.is_empty());
        for at in lost.units.iter().chain(&lost.land) {
            assert!(table.stage().at(*at, 0.0).is_some_and(free), "{at} was taken");
        }
        assert_eq!(table.stage().view().zoom, left.zoom);
        let rests = table.stage().view();
        (0..60).for_each(|_| table.frame());
        assert_eq!(table.stage().view(), rests, "without a touch it stands still");
    }

    #[test]
    fn without_follow_the_planet_stays_where_the_player_left_it() {
        let mut table = Table::new(attack("red 6 38-42 63\nred rank1 38 39 63\npanels 41\nstore 40 5 7"));
        table.shared.save.settings.follow = false;
        table.play.frame(&mut table.shared, 0.0, &mut table.picture);
        let left = table.stage().view();
        while table.runs() {
            table.frame();
            assert_eq!(table.stage().view(), left, "after {} s", table.seconds);
        }
        (0..40).for_each(|_| table.frame());
        assert!(!table.game().lost().units.is_empty(), "there was something to go to");
        assert_eq!(table.stage().view(), left);
    }

    #[test]
    fn a_move_at_the_rim_turns_the_planet() {
        let mut table = Table::new(learns());
        table.play.frame(&mut table.shared, 0.0, &mut table.picture);
        table.end();
        (0..40).for_each(|_| table.frame());
        for at in (0..table.game().state().tiles.len()).step_by(7) {
            table.play.stage.as_mut().unwrap().follow(&[vec![at]], 0.1);
            (0..10).for_each(|_| table.frame());
            let well = table.stage().well(at);
            assert!(well > 0.45, "{at}: {well}");
        }
    }

    #[test]
    fn without_a_loss_it_goes_back_to_where_it_was_left() {
        let mut table = Table::new(learns());
        table.play.frame(&mut table.shared, 0.0, &mut table.picture);
        table.end();
        (0..40).for_each(|_| table.frame());
        let stage = table.play.stage.as_mut().unwrap();
        let left = stage.view();
        stage.follow(&[vec![0, 1]], 0.1);
        (0..10).for_each(|_| table.frame());
        assert_ne!(table.stage().view(), left);
        table.play.stage.as_mut().unwrap().go_back(&[]);
        // A tap on the way back is one on what is seen then. After it the planet goes on.
        table.frame();
        let (id, x, y) = (1, 300.0, 700.0);
        table.play.input(&mut table.shared, Input::Press { id, x, y });
        let held = table.stage().view();
        (0..10).for_each(|_| table.frame());
        assert_eq!(table.stage().view(), held, "nothing turns under a finger");
        table.play.input(&mut table.shared, Input::Cancel { id });
        (0..10).for_each(|_| table.frame());
        assert_eq!(table.stage().view(), left);
    }

    #[test]
    fn whose_turns_run_is_known() {
        let mut state = hand::land("red 6 38-42\npanels 41\nstore 40 5 7");
        state.goal = Goal::Land { percent: 60, turns: 3 };
        assert_eq!(counts(&state), None);
        state.streak[Side::Blue as usize] = 2;
        assert_eq!(counts(&state), Some((Side::Blue, 1)));
    }

    #[test]
    fn what_a_rival_learns_stands_on_his_edge_for_one_move() {
        let mut table = Table::new(learns());
        table.frame();
        let mut long = FRAME;
        while table.runs() {
            table.frame();
            let step = table.play.watch.as_ref().and_then(|watch| watch.step.as_ref());
            if step.is_some_and(|step| step.learnt.is_some()) && table.game().state().learnt[3].is_empty() {
                long += FRAME;
            }
        }
        assert!((MOVE / 2.0 - FRAME * 2.0..=MOVE).contains(&long), "{long} seconds");
        assert!(!table.game().state().learnt[3].is_empty());
    }

    #[test]
    fn a_side_begins_as_near_as_the_player_was_and_only_goes_out() {
        let mut game = Match::start(&rules::Free { size: 5, rivals: 3, sharp: 3, planet: 3 }.level());
        for _ in 0..3 {
            game.send(Command::End).unwrap();
            while game.state().side != PLAYER && game.rival().is_some() {}
        }
        game.send(Command::End).unwrap();
        let mut table = Table::new(game);
        table.frame();
        let stage = table.play.stage.as_mut().unwrap();
        stage.fly(planet::View { zoom: 1., ..stage.view() });
        let mut last = table.stage().view().zoom;
        // For each side whether the planet came nearer or not, each time that changed.
        let mut ways: Vec<(Side, Vec<bool>)> = Vec::new();
        while table.runs() {
            let side = table.game().state().side;
            if ways.last().is_none_or(|(of, _)| *of != side) {
                ways.push((side, Vec::new()));
            }
            table.frame();
            let zoom = table.stage().view().zoom;
            let (_, way) = ways.last_mut().unwrap();
            if zoom != last && table.runs() && way.last() != Some(&(zoom > last)) {
                way.push(zoom > last);
            }
            assert!(zoom <= 1.0, "no nearer than the player");
            last = zoom;
        }
        assert_eq!(ways.len(), 3);
        assert!(
            ways.iter().all(|(_, way)| [&[][..], &[true], &[false], &[true, false]].contains(&&way[..])),
            "{ways:?}"
        );
        assert!(ways.iter().any(|(_, way)| way.first() == Some(&true)), "{ways:?}");
        assert!(ways.iter().any(|(_, way)| way.last() == Some(&false)), "{ways:?}");
    }
}
