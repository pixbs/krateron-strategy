//! A match on the screen. Each part of it has its own file.

pub(crate) mod ending;
pub(crate) mod hand;
pub(crate) mod hints;
pub(crate) mod hud;
pub(crate) mod lost;
pub(crate) mod motion;
pub(crate) mod pause;
pub(crate) mod rival;
pub(crate) mod signs;
pub(crate) mod skills;
pub(crate) mod stage;
pub(crate) mod teach;
#[cfg(test)]
mod whole;

use kit::{Picture, Tone};
use planet::build::marks::Marks;
use rules::{Command, Event, Purchase, Side, State, TileId};

use crate::match_::{Match, PLAYER};
use crate::place::{self, Frame, Go, Place, Shared};
use crate::sound::{Ear, Sound};
use crate::{Control, Input, Key, controls};
use ending::{Ended, Ending};
use hand::Hand;
use hud::{Chosen, Hud, Press, Touch, View, Way, Zones};
use lost::Loss;
use motion::Motion;
use pause::{Pause, Paused};
use rival::Watch;
use signs::Sign;
use skills::{Touched, Tree};
use stage::{Room, Stage, Tap};
use teach::{Missed, Teach};

/// Pictures a second while signs hop.
const BEAT: f64 = 12.0;
/// From when to when a rival calls who is about to win, in seconds of the player's turn.
const CALLS: [f64; 2] = [0.3, 1.3];

/// The match in `Shared::save`, as it is seen and played.
pub(crate) struct Play {
    /// The match that begins with the first input or frame.
    begin: Option<Begin>,
    stage: Option<Stage>,
    hand: Hand,
    hud: Hud,
    pause: Pause,
    teach: Teach,
    tree: Tree,
    /// What the player did last, as long as it moves.
    moving: Option<Motion>,
    /// Where the last command drove a rival's base to: the stones of the way lie there until the next one.
    fled: Vec<(Side, [TileId; 2])>,
    /// It is a rival's turn.
    watch: Option<Watch>,
    /// A rival who is about to win calls, and for how many seconds he does.
    calls: Option<(Side, f64)>,
    /// What was lost and looked at last, and how often in a row.
    looked: Option<(Loss, usize)>,
    /// For what the player does.
    ear: Ear,
    /// Somebody has won.
    ending: Option<Ending>,
    /// The planet with a thing on it that is not bought yet.
    ghost: Option<(Purchase, Picture)>,
    /// The match or the hand changed since the planet was told.
    changed: bool,
    /// Something moved in the last picture, so its end has to be drawn too.
    moved: bool,
    time: f64,
    /// Which of the things for the keys has the focus.
    focus: Option<usize>,
    go: Option<Go>,
}

enum Begin {
    Level(usize),
    /// The match that was left.
    Left,
    /// A match for a scene, and what is in hand.
    Scene(Box<Match>),
}

impl Play {
    /// A level from its start, 0 is the first.
    pub fn start(level: usize) -> Self {
        Self::new(Begin::Level(level), Hand::default())
    }

    /// Goes on with the match in `Shared::save`.
    pub fn left() -> Self {
        Self::new(Begin::Left, Hand::default())
    }

    /// A match as it stands.
    pub fn scene(game: Match) -> Self {
        Self::holding(game, Hand::default())
    }

    /// The same with something in hand.
    fn holding(game: Match, hand: Hand) -> Self {
        Self::new(Begin::Scene(Box::new(game)), hand)
    }

    fn new(begin: Begin, hand: Hand) -> Self {
        Self {
            begin: Some(begin),
            stage: None,
            hand,
            hud: Hud::new(),
            pause: Pause::default(),
            teach: Teach::default(),
            tree: Tree::default(),
            moving: None,
            fled: Vec::new(),
            watch: None,
            calls: None,
            looked: None,
            ear: Ear::default(),
            ending: None,
            ghost: None,
            changed: true,
            moved: false,
            time: 0.0,
            focus: None,
            go: None,
        }
    }

    fn ready(&mut self, shared: &mut Shared) {
        // The planet lies as at the start of its level, however far the match is.
        let first = match self.begin.take() {
            None => return,
            Some(Begin::Left) => return self.again(shared),
            Some(Begin::Scene(game)) => {
                let first = game.state().clone();
                shared.save.playing = Some(*game);
                first
            }
            Some(Begin::Level(level)) => {
                let level = &shared.levels[level];
                shared.save.playing = Some(Match::start(level));
                let first = level.first.clone();
                keep(shared);
                self.teach = Teach::of(shared);
                first
            }
        };
        let stage = self.stage.insert(Stage::new(&first));
        if let Some(Chosen::Tile(at)) = self.hand.chosen {
            stage.turn_to(at);
        }
    }

    /// The match in `Shared::save` is another one than before.
    fn again(&mut self, shared: &Shared) {
        let Some(game) = &shared.save.playing else { return };
        if let Some(level) = shared.levels.iter().find(|level| level.id == game.level()) {
            self.stage = Some(Stage::new(&level.first));
        }
        self.teach = Teach::of(shared);
        self.ending = None;
        self.watch = None;
        self.fled.clear();
        self.stop();
    }

    /// Gives a command of the player. Without one only the hand has changed.
    fn act(&mut self, shared: &mut Shared, command: Option<Command>) {
        self.changed = true;
        self.moving = None;
        self.focus = None;
        let (Some(command), Some(game)) = (command, &mut shared.save.playing) else { return };
        let before = game.state().clone();
        let Ok(mut events) = game.send(command) else { return shared.output.sounds.push(Sound::No) };
        self.teach.right();
        self.fled = fled(command, &events);
        let mut sounds = self.ear.hear(&events);
        if matches!(command, Command::Learn(..)) {
            sounds.push(Sound::Build);
        }
        // Income is not seen on the planet: nobody waits for it.
        events.retain(|event| !matches!(event, Event::Income { .. }));
        self.moving = Some(Motion::new(&before, game.state(), &events, shared.still));
        if command == Command::End && game.state().side == PLAYER && game.state().winner.is_none() {
            sounds.push(Sound::Turn);
        }
        shared.output.sounds.append(&mut sounds);
        keep(shared);
    }

    fn press(&mut self, shared: &mut Shared, press: Press) {
        let Some(game) = &mut shared.save.playing else { return };
        self.hand.focus = None;
        let mut back = None;
        let command = match press {
            Press::Undo => {
                back = Some(game.state().clone());
                game.undo();
                self.fled.clear();
                self.hand = Hand::default();
                keep(shared);
                None
            }
            Press::End => {
                self.hand = Hand::default();
                Some(Command::End)
            }
            Press::Pause => {
                self.pause.open();
                self.stop();
                None
            }
            Press::Go(at) => {
                self.hand.go(game, at);
                if let Some(stage) = &mut self.stage {
                    stage.turn_to(at);
                }
                None
            }
            Press::Buy(what) => self.hand.buy(game, what),
            // It stays in hand: now it can go.
            Press::Again(at) => Some(Command::Again(at)),
            Press::Skills => {
                self.tree.open(game);
                None
            }
            Press::Look(loss) => {
                let next = self.looked.filter(|(last, _)| *last == loss).map_or(0, |(_, count)| count + 1);
                self.looked = Some((loss, next));
                let tiles = loss.tiles(game.lost());
                if let (Some(stage), false) = (&mut self.stage, tiles.is_empty()) {
                    stage.turn_to(tiles[next % tiles.len()]);
                }
                None
            }
        };
        let chosen = matches!(press, Press::Go(_) | Press::Again(_));
        self.act(shared, command);
        if press == Press::Skills {
            self.hint(shared);
        }
        if let (Some(before), Some(game)) = (back, &shared.save.playing) {
            self.moving = Some(Motion::undo(&before, game.state(), shared.still));
        }
        if shared.output.sounds.is_empty() {
            shared.output.sounds.push(if chosen { Sound::Choose } else { Sound::Tap });
        }
    }

    /// The pause has opened: nothing stays in hand, for the match may begin anew.
    fn stop(&mut self) {
        self.hand = Hand::default();
        self.hud = Hud::new();
        self.tree = Tree::default();
        self.moving = None;
        self.focus = None;
        self.changed = true;
    }

    fn view<'a>(&self, game: &'a Match) -> View<'a> {
        let way = match () {
            () if self.tree.is_there() => Way::Taken,
            () if self.teach.is_first() => Way::Line,
            () => Way::Open,
        };
        View { way, ..self.hand.view(game) }
    }

    /// What was done to the pipes. False if it was not for them.
    fn learn(&mut self, shared: &mut Shared, touched: Touched) -> bool {
        match touched {
            Touched::Past => return false,
            Touched::Held => {}
            Touched::Chose => {
                self.hint(shared);
                shared.output.sounds.push(Sound::Choose);
            }
            Touched::Refused => shared.output.sounds.push(Sound::No),
            Touched::Learn(command) => self.act(shared, Some(command)),
        }
        true
    }

    /// Another skill is in hand. A far shore may lie behind the planet, so it turns there.
    fn hint(&mut self, shared: &Shared) {
        self.changed = true;
        let (Some(game), Some(stage)) = (&shared.save.playing, &mut self.stage) else { return };
        let stones = self.tree.in_hand().map_or(Vec::new(), |skill| hints::stones(game.state(), skill));
        if let Some(shore) = stones.first() {
            stage.turn_to(*shore);
        }
    }

    /// Back from the pipes, and the planet hints at nothing.
    fn close(&mut self) {
        self.tree.close();
        self.changed = true;
    }

    /// What the hand marks, and where the skill in hand counts.
    fn marks(&self, game: &Match) -> Marks {
        let mut marks = self.hand.marks(game);
        if let Some(skill) = self.tree.in_hand() {
            marks.stones.extend(hints::stones(game.state(), skill));
        }
        marks
    }

    /// What the columns leave is for the planet.
    fn turn(&mut self, zones: &Zones, input: Input) -> Option<Tap> {
        let place = |x, y| {
            let (x, y) = zones.pixel(x, y);
            (x as f32, y as f32)
        };
        let input = match input {
            Input::Press { id, x, y } => {
                let (x, y) = place(x, y);
                Input::Press { id, x, y }
            }
            Input::Move { id, x, y } => {
                let (x, y) = place(x, y);
                Input::Move { id, x, y }
            }
            Input::Release { id, x, y } => {
                let (x, y) = place(x, y);
                // A quick finger may lift where it was never seen to go.
                if let Some(stage) = &mut self.stage {
                    stage.input(Input::Move { id, x, y });
                }
                Input::Release { id, x, y }
            }
            Input::Wheel { x, y, notches } => {
                let (x, y) = place(x, y);
                Input::Wheel { x, y, notches }
            }
            other => other,
        };
        self.stage.as_mut()?.tap(input)
    }

    fn tap(&mut self, shared: &mut Shared, tap: Tap) {
        self.changed |= self.moving.take().is_some();
        if self.tree.is_open() {
            return self.close();
        }
        let (Some(game), Some(stage)) = (&shared.save.playing, &mut self.stage) else { return };
        if game.state().side != PLAYER || game.state().winner.is_some() {
            return;
        }
        let tile = match tap {
            Tap::Tile(at) if stage.nearer(at) => return,
            Tap::Tile(at) => Some(at),
            Tap::Sky => None,
        };
        self.hand.focus = None;
        self.hand(shared, tile);
    }

    /// The hand taps a tile, or the sky.
    fn hand(&mut self, shared: &mut Shared, tile: Option<TileId>) {
        let Some(game) = &shared.save.playing else { return };
        let before = self.hand.chosen;
        let sends = self.hand.unit(game).is_some_and(|(_, side, _)| side == PLAYER);
        let command = self.hand.tap(game, tile);
        match (before, self.hand.chosen) {
            _ if command.is_some() => {}
            (before, Some(now)) if before != Some(now) => shared.output.sounds.push(Sound::Choose),
            // The unit cannot go there.
            (Some(Chosen::Unit(from)), None) if sends && tile.is_some_and(|at| at != from) => {
                shared.output.sounds.push(Sound::No);
            }
            _ => {}
        }
        if command.is_none() {
            self.teach.tapped(game, tile, before, self.hand.chosen);
        }
        self.act(shared, command);
    }

    fn key(&mut self, shared: &mut Shared, key: Key) {
        let Some(game) = &shared.save.playing else { return };
        let own = game.state().side == PLAYER && game.state().winner.is_none();
        match key {
            Key::Next | Key::Accept if self.tree.is_open() => {
                let touched = if key == Key::Next { self.tree.next(game) } else { self.tree.learn(game) };
                self.learn(shared, touched);
            }
            Key::Undo | Key::End if self.tree.is_open() => {}
            Key::Undo if own && game.can_undo() => self.press(shared, Press::Undo),
            Key::End if own => self.press(shared, Press::End),
            Key::Next if own => self.next(shared),
            Key::Accept if own => {
                if let Some(focus) = self.focus {
                    Place::press(self, shared, focus);
                }
            }
            Key::Accept | Key::End => {
                if let (Some(watch), Some(stage)) = (&mut self.watch, &mut self.stage) {
                    watch.hurry(stage);
                }
            }
            Key::Left | Key::Right | Key::Up | Key::Down => {
                if let Some(stage) = &mut self.stage {
                    stage.input(Input::Key(key));
                    if let Some(watch) = &mut self.watch {
                        watch.touch(stage, Input::Key(key), None);
                    }
                }
            }
            _ => {}
        }
    }

    /// The focus goes through the controls that can be pressed: tiles first, then columns.
    fn next(&mut self, shared: &Shared) {
        let controls = self.controls(shared);
        let from = self.focus.map_or(0, |last| last + 1);
        self.focus = (from..controls.len()).chain(0..controls.len()).find(|at| controls[*at].on);
        let (Some(game), Some(stage)) = (&shared.save.playing, &mut self.stage) else { return };
        let stops = controls::stops(game, &self.hand);
        let zones = Zones::new(&shared.screen);
        self.hand.focus = self.focus.and_then(|at| stops.get(at)).map(|stop| stop.at);
        // Nothing lies there: no column keeps the pointer.
        let (mut x, mut y) = (-1.0, -1.0);
        if let Some(at) = self.hand.focus {
            stage.turn_to(at);
        } else if let Some(at) = self.focus {
            (x, y) = controls[at].finger(&shared.screen);
        }
        self.hud.touch(&self.view(game), &zones, Input::Hover { x, y });
        self.changed = true;
    }

    /// A tile is pressed by its name or by a key, wherever it lies.
    fn choose(&mut self, shared: &mut Shared, at: TileId) {
        if let Some(stage) = &mut self.stage {
            stage.turn_to(at);
        }
        self.hand.focus = None;
        self.hand(shared, Some(at));
    }

    /// The planet of this moment. True if it is another picture than before.
    fn planet(&mut self, game: &Match, seconds: f64, room: Room, still: bool) -> bool {
        self.changed |= self.moving.as_mut().is_some_and(|motion| motion.step(seconds));
        let marks = self.changed.then(|| self.marks(game));
        let Some(stage) = &mut self.stage else { return false };
        let had = self.ghost.is_some();
        if let Some(marks) = marks {
            if game.state().side == PLAYER {
                stage.idle.clone_from(&game.answers().idle);
            }
            match (&self.moving, self.watch.as_ref().and_then(Watch::motion)) {
                (Some(motion), _) => motion.show(stage, &marks),
                (_, Some(motion)) => motion.show(stage, &Marks::default()),
                _ => stage.show(game.state(), &marks),
            }
            self.ghost = None;
        }
        self.moving = self.moving.take().filter(|motion| !motion.over());
        let what = self.hud.pointed().or(self.hand.buying);
        let with = what.and_then(|what| Some((what, self.hand.ghost(game, what)?)));
        let Some((what, with)) = with else {
            self.ghost = None;
            return stage.step(seconds, room, still) || had;
        };
        let size = (room.frame.width, room.frame.height);
        if self.ghost.as_ref().is_some_and(|(last, p)| *last == what && (p.width, p.height) == size) {
            return false;
        }
        stage.step(seconds, room, still);
        let marks = self.hand.marks(game);
        self.ghost = Some((what, ghost(stage, game.state(), &with, &marks, room, still)));
        true
    }

    /// The rival's turn goes on. True while it is his.
    fn rival(&mut self, shared: &mut Shared, seconds: f64) -> bool {
        let (Some(game), Some(stage)) = (&mut shared.save.playing, &mut self.stage) else { return false };
        let his = |game: &Match| game.state().side != PLAYER && game.winner().is_none();
        if !his(game) {
            self.watch = None;
            return false;
        }
        let watch = self.watch.get_or_insert_default();
        watch.step(game, stage, seconds, shared.save.settings.rival, shared.still);
        shared.output.soft.append(&mut watch.sounds);
        if his(game) {
            return true;
        }
        self.watch = None;
        self.looked = None;
        self.changed = true;
        if game.winner().is_none() {
            shared.output.sounds.push(Sound::Turn);
        }
        self.calls = rival::calls(game.state()).map(|side| (side, 0.0));
        keep(shared);
        false
    }

    /// Once, after the stones of the player stand.
    fn call(&mut self, seconds: f64) -> bool {
        self.calls =
            self.calls.map(|(side, time)| (side, time + seconds)).filter(|(_, time)| *time < CALLS[1]);
        self.hud.calls = self.calls.filter(|(_, time)| *time >= CALLS[0]).map(|(side, _)| side);
        self.calls.is_some()
    }
}

/// From where to where each base of a rival went, and where a realm that was cut has its second one.
fn fled(command: Command, events: &[Event]) -> Vec<(Side, [TileId; 2])> {
    let Command::Move { to: from, .. } = command else { return Vec::new() };
    let way = |event: &Event| match *event {
        Event::BaseMoved { to, side, .. } | Event::BaseFounded { at: to, side } => Some((side, [from, to])),
        _ => None,
    };
    events.iter().filter_map(way).filter(|(side, _)| *side != PLAYER).collect()
}

/// Hands the text to keep to the shell.
fn keep(shared: &mut Shared) {
    shared.output.save = Some(shared.save.to_string());
}

/// The planet with something that is not there yet: its night is shade, its light is out.
fn ghost(stage: &mut Stage, now: &State, with: &State, marks: &Marks, room: Room, still: bool) -> Picture {
    let mut painted = |state: &State| {
        stage.show(state, marks);
        stage.step(0.0, room, still);
        let mut picture = Picture::new(room.frame.width, room.frame.height, Tone::Glacier);
        stage.draw(&mut picture);
        picture
    };
    let mut picture = painted(with);
    let without = painted(now);
    for (tone, before) in picture.tones.iter_mut().zip(&without.tones) {
        let lit = !matches!(tone, Tone::Shade | Tone::Glacier | Tone::Snow);
        if tone != before && lit {
            *tone = Tone::Shade;
        }
    }
    picture
}

impl Place for Play {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        self.ready(shared);
        if matches!(input, Input::Press { .. } | Input::Key(_)) {
            self.teach.touched();
        }
        let zones = Zones::new(&shared.screen);
        let open = self.pause.is_open();
        if !open && let Some(ending) = &mut self.ending {
            match ending.input(shared, input) {
                Ended::Past => drop(self.turn(&zones, input)),
                Ended::Held => {}
                Ended::Begun => self.again(shared),
                Ended::Levels => self.go = Some(Go::Levels),
                Ended::Pause => self.pause.open(),
            }
            return;
        }
        if !open && self.tree.is_open() && input == Input::Key(Key::Back) {
            return self.close();
        }
        match self.pause.input(shared, input) {
            Paused::Past => {}
            Paused::Held => {
                if !open {
                    self.stop();
                }
                self.changed = true;
                let runs = shared.save.playing.as_ref().is_some_and(|game| game.winner().is_none());
                if self.ending.is_some() && runs {
                    self.again(shared);
                }
                if shared.save.playing.as_ref().is_some_and(|game| game.kept().is_empty()) {
                    self.teach = Teach::of(shared);
                }
                return;
            }
            Paused::Levels => {
                self.go = Some(Go::Levels);
                return;
            }
        }
        if let Input::Key(key) = input {
            return self.key(shared, key);
        }
        let Some(game) = &shared.save.playing else { return };
        if self.tree.is_open() {
            let touched = self.tree.touch(game, &zones, input);
            if self.learn(shared, touched) {
                return;
            }
        }
        let Some(game) = &shared.save.playing else { return };
        match self.hud.touch(&self.view(game), &zones, input) {
            Touch::Tap(press) => self.press(shared, press),
            Touch::Held => {
                if let (Input::Release { .. }, Some(place)) = (input, self.hud.refused()) {
                    shared.output.sounds.push(Sound::No);
                    self.teach.wrong(Missed::Column(place));
                }
            }
            Touch::Past => {
                let tap = self.turn(&zones, input);
                if let (Some(watch), Some(stage)) = (&mut self.watch, &mut self.stage) {
                    watch.touch(stage, input, tap);
                } else if let Some(tap) = tap {
                    self.tap(shared, tap);
                }
            }
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        self.ready(shared);
        let still = shared.still;
        let zones = Zones::new(&shared.screen);
        let mut moves = self.pause.step(seconds, still);
        let paused = self.pause.is_open();
        // While the pause is open no time goes by in the match.
        let seconds = if paused { 0.0 } else { seconds };
        // The last move is seen before the end begins.
        if self.ending.is_none() && !self.changed && self.moving.is_none() {
            self.ending = Ending::of(shared);
        }
        if !paused && let (Some(ending), Some(stage)) = (&mut self.ending, &mut self.stage) {
            let fresh = ending.step(seconds, shared, stage) || shared.stale || moves;
            if fresh {
                picture.tones.fill(Tone::Glacier);
                stage.draw(picture);
                ending.draw(picture, &zones);
            }
            return Frame { fresh, next: ending.next(shared, stage), go: self.go.take() };
        }
        // After its last picture comes the rival or the end.
        let acts = !paused && self.moving.is_some();
        let watches = !paused && !acts && self.rival(shared, seconds);
        let Some(game) = &shared.save.playing else {
            return Frame { go: Some(Go::Levels), ..Frame::default() };
        };
        let beat = |time: f64| (time * BEAT + 1e-6).floor();
        let before = beat(self.time);
        self.time += seconds;
        let mut fresh = self.planet(game, seconds, Room::of(&zones), still);
        fresh |= shared.stale || self.changed || self.moved || (!still && beat(self.time) != before);
        self.changed = false;
        let calls = self.call(seconds);
        if !paused {
            moves |= self.tree.step(seconds, still);
        }
        let view = self.view(game);
        if !paused {
            moves |= calls | self.hud.step(&view, &zones, seconds, still);
        }
        fresh |= self.teach.step(game, seconds);
        self.hud.comes = self.moving.as_ref().and_then(Motion::comes);
        // His edge grows and his way lies there longer and longer.
        fresh |= moves || watches;
        self.moved = moves;
        if fresh && let Some(stage) = &self.stage {
            picture.tones.fill(Tone::Glacier);
            match &self.ghost {
                Some((_, ghost)) => picture.tones.copy_from_slice(&ghost.tones),
                None => stage.draw(picture),
            }
            if paused {
                self.pause.draw(picture, shared, &zones);
            } else {
                let mut signs = signs::signs(game, &self.hand, self.hud.pressed());
                self.teach.first(game, &mut signs);
                // Nothing is bought while the pipes stand there, and no more than three things are hinted at.
                signs.retain(|sign| !self.tree.is_there() || matches!(sign.name, "lamp" | "dark"));
                let hints = self.tree.in_hand().map_or(Vec::new(), |skill| hints::signs(game.state(), skill));
                for hint in hints {
                    if !signs.iter().any(|sign| sign.at == hint.at) {
                        signs.push(hint);
                    }
                }
                let motion = self.moving.as_ref().or(self.watch.as_ref().and_then(Watch::motion));
                let hops = motion.map_or(Vec::new(), Motion::hops);
                // No other ore calls while one comes.
                signs.retain(|sign| {
                    hops.is_empty() || sign.name != "ore" && !hops.iter().any(|(at, _)| *at == sign.at)
                });
                signs.extend(hops.into_iter().map(|(at, up)| Sign::ore(at, up)));
                // The base itself flies there first.
                for &(side, ends) in self.fled.iter().filter(|_| self.moving.is_none()) {
                    rival::way(picture, stage, side, ends, rival::STONES);
                }
                signs::draw(
                    picture,
                    stage,
                    game.state(),
                    &signs,
                    (!still).then_some(beat(self.time) as u32),
                    self.teach.high(),
                );
                if let Some(watch) = &self.watch {
                    watch.draw_way(picture, stage);
                }
                self.hud.draw(picture, &view, &zones);
                self.tree.draw(picture, game, &zones);
                if self.hud.is_free() && !self.tree.is_there() {
                    self.teach.draw(picture, &zones);
                }
                if let Some(watch) = &self.watch {
                    watch.draw_edge(picture, still);
                    watch.draw_learnt(picture, &zones);
                }
            }
        }
        let waits = match () {
            () if !paused && game.winner().is_some() => Some(0.0),
            () if moves || watches || acts => Some(1.0 / 60.0),
            () => None,
        };
        let planet = self.stage.as_ref().filter(|_| !paused).and_then(Stage::next);
        let line = if paused { None } else { self.teach.next(game) };
        let next = [waits, planet, line].into_iter().flatten().reduce(f64::min);
        Frame { fresh, next, go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        match &shared.save.playing {
            _ if self.pause.is_open() => self.pause.controls(shared, &zones),
            _ if let Some(ending) = &self.ending => ending.controls(&zones),
            Some(game) if self.tree.is_open() => {
                let mut controls = self.tree.controls(game, &zones);
                controls.extend(self.hud.controls(&self.view(game), &zones));
                controls
            }
            Some(game) => {
                let tiles =
                    |stage| controls::tiles(controls::stops(game, &self.hand), game.state().n, stage, &zones);
                let mut controls = self.stage.as_ref().map_or(Vec::new(), tiles);
                controls.extend(self.hud.controls(&self.view(game), &zones));
                controls
            }
            None => Vec::new(),
        }
    }

    fn press(&mut self, shared: &mut Shared, control: usize) {
        let playing = shared.save.playing.as_ref().filter(|_| !self.pause.is_open() && self.ending.is_none());
        if let Some(game) = playing.filter(|_| self.tree.is_open()) {
            let touched = self.tree.press(game, control);
            if !self.learn(shared, touched) {
                place::touch(self, shared, control);
            }
            return;
        }
        let stop = playing.and_then(|game| controls::stops(game, &self.hand).into_iter().nth(control));
        if let Some(stop) = stop {
            if stop.on {
                self.choose(shared, stop.at);
            }
        } else {
            place::touch(self, shared, control);
        }
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        let zones = Zones::new(&shared.screen);
        match &shared.save.playing {
            _ if self.pause.is_open() => self.pause.said(shared, &zones),
            _ if let Some(ending) = &self.ending => ending.said(&zones),
            Some(game) => {
                let level = shared.levels.iter().find(|level| level.id == game.level());
                let focus = self.focus.and_then(|at| self.controls(shared).get(at).map(|c| c.name.clone()));
                let focus = focus.unwrap_or_else(|| self.tree.said(game));
                let mut said = vec![focus];
                said.extend(controls::said(game, &self.hand, level.and_then(|level| level.line.as_deref())));
                said
            }
            None => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use rules::{Cover, Rank, neighbours};

    use super::*;
    use crate::Screen;

    pub const PHONE: Screen =
        Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    /// A match on a screen, played with nothing but presses.
    pub struct Table {
        pub shared: Shared,
        pub play: Play,
        pub picture: Picture,
        pub taps: u32,
        /// Every sound since the start, as a border gets it.
        heard: Vec<String>,
        claims: usize,
    }

    impl Table {
        pub fn new(level: usize) -> Self {
            Self::on(PHONE, None, Play::start(level - 1))
        }

        /// On any screen, with a text that was kept.
        pub fn on(screen: Screen, saved: Option<&str>, play: Play) -> Self {
            let mut shared = Shared::new(saved);
            (shared.calm, shared.still) = (true, true);
            shared.screen = screen;
            let picture = shared.screen.picture();
            let mut table = Self { shared, play, picture, taps: 0, heard: Vec::new(), claims: 0 };
            table.wait();
            table
        }

        /// The level is won and kept, and the end stands on the screen.
        pub fn won(&self, level: u32) -> Option<&State> {
            self.play.ending.as_ref().and_then(|_| self.shared.save.won.get(&level))
        }

        /// A unit that still has something to do.
        fn unit(&self) -> Option<TileId> {
            self.shared.save.playing.as_ref()?.answers().useful.units.first().copied()
        }

        pub fn game(&self) -> &Match {
            self.shared.save.playing.as_ref().unwrap()
        }

        /// Until it is the player's turn and nothing moves.
        pub fn wait(&mut self) {
            for _ in 0..200 {
                if self.frame().is_none() {
                    return;
                }
            }
            panic!("something moves for ever");
        }

        fn frame(&mut self) -> Option<f64> {
            let next = self.play.frame(&mut self.shared, 0.25, &mut self.picture).next;
            self.shared.output.settle(true);
            self.heard.extend(self.shared.output.sound_text().lines().map(String::from));
            next
        }

        /// Where a pixel of the picture lies on the screen.
        pub fn place(&self, [x, y]: [i32; 2]) -> (f32, f32) {
            Control { name: String::new(), place: [x, y, 1, 1], on: true }.finger(&self.shared.screen)
        }

        /// At a pixel of the picture.
        pub fn tap(&mut self, x: i32, y: i32) {
            let (x, y) = self.place([x, y]);
            self.play.input(&mut self.shared, Input::Press { id: 1, x, y });
            self.frame();
            let (before, heard) =
                (self.shared.save.playing.as_ref().map(Match::kept).map(<[_]>::len), self.heard.len());
            let first = self.shared.save.playing.as_ref().map(|game| game.state().clone());
            self.play.input(&mut self.shared, Input::Release { id: 1, x, y });
            self.wait();
            self.taps += 1;
            // What was done since is heard, all of it and nothing twice.
            let cut =
                self.shared.save.playing.as_ref().is_some_and(|game| game.winner() != game.state().winner);
            if cut {
                // The turn in which the player's last base fell has no end, so it is not kept.
                self.claims = 0;
                return;
            }
            if let (Some(before), Some(first), Some(game)) = (before, first, &self.shared.save.playing)
                && let Some(done) = game.kept().get(before..).filter(|done| !done.is_empty())
            {
                assert_eq!(self.heard[heard..], sounds(first, done, &mut self.claims));
            }
        }

        pub fn tile(&mut self, at: TileId) {
            let [x, y] = self.play.stage.as_ref().unwrap().at(at, 0.0).expect("the tile is in sight");
            self.tap(x, y);
        }

        pub fn control(&self, name: &str) -> Option<[i32; 4]> {
            let controls = self.play.controls(&self.shared);
            controls.into_iter().find(|control| control.name == name && control.on).map(|c| c.place)
        }

        pub fn column(&mut self, name: &str) {
            let place = self.control(name).unwrap_or_else(|| panic!("{name} can be pressed"));
            self.tap(place[0] + place[2] / 2, place[1] + (place[3] / 2).min(12));
        }

        /// The unit goes where it takes something, else nearer to what is not red.
        fn go(&mut self, unit: TileId) {
            self.tile(unit);
            let state = self.game().state();
            let ways = self.game().answers().ways(unit).unwrap();
            let to = ways.fight.first().or_else(|| {
                let foreign = |at: &TileId| state.tiles[*at].side.is_some_and(|side| side != PLAYER);
                let far = |to: &&TileId| steps(state, **to, &foreign);
                ways.claim.iter().min_by_key(far)
            });
            if let Some(&to) = to {
                self.tile(to);
                if let Some(game) = &self.shared.save.playing {
                    assert_eq!(game.state().tiles[to].side, Some(PLAYER), "the tap on {to} counts");
                }
            }
        }
    }

    /// How commands sound, told from the tiles before each of them. `claims`: those of the player's turn so far.
    fn sounds(mut state: State, commands: &[Command], claims: &mut usize) -> Vec<String> {
        let (mut heard, mut rival) = (Vec::new(), 0);
        let mut announced = false;
        for &command in commands {
            let side = state.side;
            let (next, events) = rules::apply(&state, command).unwrap();
            let any = |found: fn(&Event) -> bool| events.iter().any(found);
            let dark = any(|e| matches!(e, Event::Dark { .. }));
            let grown = any(|e| matches!(e, Event::Spread { .. }));
            let count = if side == PLAYER { &mut *claims } else { &mut rival };
            let mut now = Vec::new();
            match command {
                Command::Move { to, .. } => {
                    let tile = state.tiles[to];
                    let foreign = tile.side != Some(side);
                    match tile.cover {
                        Cover::Base if foreign => now.push("base-taken".into()),
                        Cover::Panels | Cover::Drill if foreign => now.push("take".into()),
                        _ if tile.unit.is_some() => now.push("take".into()),
                        _ => {}
                    }
                    if foreign {
                        now.push(format!("claim-{}", *count % 5 + 1));
                        *count += 1;
                    } else {
                        now.push("step".into());
                    }
                }
                Command::Rank(_) => now.push("rank".into()),
                Command::End if dark => now.push("dark".into()),
                Command::End if side == PLAYER && next.side != PLAYER => now.push("tap".into()),
                Command::End => {}
                Command::Again(_) if side == PLAYER => now.push("choose".into()),
                Command::Again(_) => {}
                _ => now.push("build".into()),
            }
            if side == PLAYER {
                heard.append(&mut now);
            } else {
                // Who does nothing that can be seen is not heard.
                if !announced && (!now.is_empty() || grown) {
                    heard.push("rival half".into());
                    announced = true;
                }
                heard.extend(now.iter().map(|name| format!("{name} half")));
            }
            if command == Command::End {
                *count = 0;
                announced = false;
                if next.side == PLAYER {
                    heard.push("turn".into());
                }
            }
            state = next;
        }
        if state.winner.is_some_and(|side| side != PLAYER) {
            heard.push("loss".into());
        }
        heard
    }

    fn steps(state: &State, from: TileId, there: &dyn Fn(&TileId) -> bool) -> usize {
        let mut seen = vec![from];
        for next in 0.. {
            let Some(&at) = seen.get(next) else { break };
            if there(&at) {
                return next;
            }
            let more = neighbours(state.n, at).iter().filter(|at| state.tiles[**at].land);
            let more: Vec<TileId> = more.copied().filter(|at| !seen.contains(at)).collect();
            seen.extend(more);
        }
        usize::MAX
    }

    #[test]
    fn level_1_is_won_with_twenty_taps() {
        let mut table = Table::new(1);
        while table.won(1).is_none() && table.taps < 40 {
            if let Some(unit) = table.unit() {
                table.go(unit);
            }
            if table.won(1).is_none() {
                table.column("End turn");
            }
        }
        assert!(table.won(1).is_some());
        assert!(table.taps <= 20, "{} taps", table.taps);
        table.column("Play");
        table.column("End turn");
        let left = table.game().state().clone();
        table.play = Play::left();
        table.wait();
        assert_eq!((table.game().level(), table.game().state()), (2, &left));
        table.column("End turn");
        assert!(table.game().state().turn > left.turn);
    }

    /// Saves until it has bought once, then raises, moves and buys until the level is won. Gives how often it bought and raised.
    fn win(table: &mut Table, level: usize) -> (u32, u32) {
        let (mut bought, mut raised) = (0, 0);
        while table.won(level as u32).is_none() && table.taps < 200 {
            let base = table.game().answers().realms[0].realm.base.unwrap();
            table.column_for(base, "Unit", &mut bought);
            while let Some(unit) = table.unit().filter(|_| bought > 0) {
                if table.game().state().tiles[unit].unit.unwrap().rank == Rank::One && raised == 0 {
                    table.tile(unit);
                    if table.control("Rank up").is_some() {
                        table.column("Rank up");
                        raised += 1;
                        continue;
                    }
                    table.tile(unit);
                }
                table.go(unit);
            }
            if table.won(level as u32).is_none() {
                table.column("End turn");
            }
        }
        let end = table.won(level as u32).expect("the level is won");
        let blue = |tile: &rules::Tile| tile.cover == Cover::Base && tile.side == Some(Side::Blue);
        assert!(!end.tiles.iter().any(blue));
        (bought, raised)
    }

    impl Table {
        /// First the base, then the column, then a tile with a ring. The first time it is undone and done again.
        fn column_for(&mut self, base: TileId, name: &str, bought: &mut u32) {
            self.tile(base);
            if self.game().state().tiles[base].unit.is_some() {
                self.tile(base);
            }
            if self.control(name).is_none() {
                return self.tap(130, 100);
            }
            self.column(name);
            let ring = self.play.hand.marks(self.game()).rings[0];
            let before = self.game().state().clone();
            self.tile(ring);
            *bought += 1;
            // A unit bought onto the last tile of the rival wins.
            let Some(game) = &self.shared.save.playing else { return };
            assert!(game.state().tiles[ring].unit.is_some());
            self.tap(130, 100);
            assert_eq!(self.play.hand.chosen, None);
            if *bought == 1 {
                let after = self.game().state().clone();
                self.column("Undo");
                assert_eq!(*self.game().state(), before);
                self.tile(base);
                self.column(name);
                self.tile(ring);
                assert_eq!(*self.game().state(), after);
                self.tap(130, 100);
            }
        }
    }

    #[test]
    fn levels_3_and_4_are_won_with_taps() {
        let mut table = Table::new(3);
        let (bought, _) = win(&mut table, 3);
        assert!(bought > 0);
        // `Table::tap` has compared all but the last move.
        let count = |name: &str| table.heard.iter().filter(|heard| *heard == name).count();
        assert_eq!((count("win"), table.heard.last().unwrap().as_str()), (1, "win"));
        assert!(["base-taken", "build", "choose", "turn"].iter().all(|name| count(name) > 0));
        let (_, raised) = win(&mut Table::new(4), 4);
        assert!(raised > 0);
    }

    #[test]
    fn a_move_is_seen_and_the_next_tap_does_not_wait_for_it() {
        let mut table = Table::new(3);
        table.shared.still = false;
        let sees = |table: &mut Table| {
            (0..20)
                .take_while(|_| {
                    table.play.frame(&mut table.shared, 0.1, &mut table.picture);
                    table.play.moving.is_some()
                })
                .count()
        };
        let input = |table: &mut Table, [x, y]: [i32; 2]| {
            let (id, x, y) = (1, x as f32 * 3.0 + 1.0, y as f32 * 3.0);
            table.play.input(&mut table.shared, Input::Press { id, x, y });
            table.play.input(&mut table.shared, Input::Release { id, x, y });
        };
        let unit = table.unit().unwrap();
        let to = table.game().answers().ways(unit).unwrap().claim[0];
        for at in [unit, to] {
            let place = table.play.stage.as_ref().unwrap().at(at, 0.0).unwrap();
            input(&mut table, place);
        }
        assert!(table.game().state().tiles[to].unit.is_some());
        assert!((3..=10).contains(&sees(&mut table)));
        let [x, y, ..] = table.control("Undo").unwrap();
        input(&mut table, [x + 26, y + 12]);
        assert!(table.game().state().tiles[unit].unit.is_some());
        let place = table.play.stage.as_ref().unwrap().at(unit, 0.0).unwrap();
        input(&mut table, place);
        assert_eq!(table.play.hand.chosen, Some(Chosen::Unit(unit)));
        assert!(table.play.moving.is_none());
    }
}
