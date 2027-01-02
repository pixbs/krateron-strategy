//! A match on the screen. Each part of it has its own file.

pub(crate) mod ending;
mod everybody;
pub(crate) mod figure;
pub(crate) mod fog;
pub(crate) mod hand;
pub(crate) mod hud;
pub(crate) mod lesson;
pub(crate) mod line;
pub(crate) mod lost;
pub(crate) mod midway;
pub(crate) mod motion;
pub(crate) mod pause;
pub(crate) mod people;
pub(crate) mod rival;
mod sheet;
pub(crate) mod signs;
pub(crate) mod skills;
mod sky;
pub(crate) mod stage;
#[cfg(test)]
mod table;
pub(crate) mod talk;
pub(crate) mod teach;
pub(crate) mod things;
#[cfg(test)]
mod whole;

use kit::bar::Bar;
use kit::plate::Told;
use kit::{Picture, Tone};
use planet::build::marks::Marks;
use rules::{Command, Event, Purchase, Seen, Side, State, TileId};

use crate::match_::{Match, PLAYER, begin, called, colour, find, played};
use crate::place::{self, Frame, Go, Place, Shared};
use crate::sound::{Ear, Sound};
use crate::story::Page;
use crate::words::word;
use crate::{Control, Input, Key, controls};
use ending::{Ended, Ending};
use hand::Hand;
use hud::{Chosen, Hud, MOST, Press, Touch, View, Way, Zones};
use lesson::Lessons;
use line::{Line, Words};
use midway::Comes;
use motion::Motion;
use pause::{Pause, Paused};
use rival::Watch;
use signs::Sign;
use skills::{Touched, Tree};
use sky::Sky;
use stage::{Room, Stage, Tap};
use talk::{Speech, Talk};
use teach::{Missed, Teach};

/// Pictures a second while signs hop.
const BEAT: f64 = 12.0;

/// The match in `Shared::save`, as it is seen and played.
pub(crate) struct Play {
    /// The match that begins with the first input or frame.
    begin: Option<Begin>,
    stage: Option<Stage>,
    hand: Hand,
    hud: Hud,
    /// The turn, and the keys of its row.
    kept: (u32, [Option<Press>; MOST]),
    pause: Pause,
    teach: Teach,
    lessons: Lessons,
    tree: Tree,
    line: Line,
    talk: Talk,
    /// The ring has something to say as soon as nothing moves.
    waits: bool,
    /// What the player did last, as long as it moves.
    moving: Option<Motion>,
    /// What happened midway and is not seen yet: it comes when nothing else moves.
    comes: Option<Comes>,
    /// Where the last command drove a rival's base to: the stones of the way lie there until the next one.
    fled: Vec<(Side, [TileId; 2])>,
    /// It is a rival's turn.
    watch: Option<Watch>,
    sky: Sky,
    /// The player has tapped since the turn began: the goal and what was lost no longer show themselves.
    tapped: bool,
    /// He has turned the planet in a low window, to see what lies under the plate. Until the next tap or turn.
    looks: bool,
    /// The goal of this match was on the plate.
    aimed: bool,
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
    /// When the turn of the last person began, by that clock.
    passed: f64,
    /// The planet has still to go to the land of this person.
    lands: bool,
    /// Which of the things for the keys has the focus.
    focus: Option<usize>,
    go: Option<Go>,
}

enum Begin {
    Level {
        level: u32,
        hard: bool,
    },
    /// The match that was left.
    Left,
    /// A match for a scene, and what is in hand.
    Scene(Box<Match>),
    /// The same, and the ring speaks in it.
    Told(Box<Match>),
    /// One of those above for a scene, but these are said at its start or midway.
    Tale(Box<Begin>, Vec<Page>),
}

impl Play {
    /// A level from its start, by its number.
    pub fn start(level: u32, hard: bool) -> Self {
        Self::new(Begin::Level { level, hard }, Hand::default())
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
        let tapped = matches!(begin, Begin::Scene(_));
        Self {
            begin: Some(begin),
            stage: None,
            hand,
            hud: Hud::default(),
            pause: Pause::default(),
            teach: Teach::default(),
            lessons: Lessons::default(),
            tree: Tree::default(),
            line: Line::default(),
            kept: Default::default(),
            talk: Talk::default(),
            waits: false,
            moving: None,
            comes: None,
            fled: Vec::new(),
            watch: None,
            sky: Sky::default(),
            tapped,
            looks: false,
            aimed: false,
            ear: Ear::default(),
            ending: None,
            ghost: None,
            changed: true,
            moved: false,
            time: 0.0,
            passed: f64::NEG_INFINITY,
            lands: false,
            focus: None,
            go: None,
        }
    }

    fn ready(&mut self, shared: &mut Shared) {
        // The planet lies as at the start of its level, however far the match is.
        let (first, scenery) = match self.begin.take() {
            None => return,
            Some(Begin::Left) => return self.again(shared),
            Some(Begin::Told(game)) => {
                shared.save.playing = Some(*game);
                return self.again(shared);
            }
            Some(Begin::Tale(begin, pages)) => {
                self.begin = Some(*begin);
                self.ready(shared);
                self.teach.tale = pages;
                return;
            }
            Some(Begin::Scene(game)) => {
                let first = (game.state().clone(), game.scenery());
                shared.save.playing = Some(*game);
                first
            }
            Some(Begin::Level { level, hard }) => {
                begin(shared, level, hard, false);
                self.teach = Teach::of(shared);
                self.teach.tale = std::mem::take(&mut shared.tale);
                self.lessons = Lessons::of(shared);
                let Some(game) = &shared.save.playing else { return };
                (game.state().clone(), game.scenery())
            }
        };
        let stage = self.stage.insert(Stage::of(&first, scenery));
        if let Some(Chosen::Tile(at)) = self.hand.chosen {
            stage.turn_to(at);
        }
    }

    /// The match in `Shared::save` is another one than before.
    fn again(&mut self, shared: &Shared) {
        let Some(game) = &shared.save.playing else { return };
        if let Some(level) = find(&shared.levels, game.level()) {
            self.stage = Some(Stage::of(&played(level, game.is_hard()).first, game.scenery()));
        }
        self.opens(game);
        self.teach = Teach::of(shared);
        self.lessons = Lessons::of(shared);
        self.talk = Default::default();
        self.ending = None;
        self.watch = None;
        (self.tapped, self.looks, self.aimed) = (false, false, false);
        self.fled.clear();
        self.stop();
    }

    /// Gives a command of the player. Without one only the hand has changed.
    fn act(&mut self, shared: &mut Shared, command: Option<Command>) {
        self.changed = true;
        self.moving = None;
        self.focus = None;
        if let Some(command) = command {
            self.comes = None;
            self.give(shared, command, |game| game.send(command).ok());
        }
    }

    /// `take`: how the match takes the command, None if it does not.
    fn give(
        &mut self,
        shared: &mut Shared,
        command: Command,
        take: impl FnOnce(&mut Match) -> Option<Vec<Event>>,
    ) {
        let Some(game) = &mut shared.save.playing else { return };
        let (before, offered) = (game.state().clone(), game.answers().forecast.wins);
        let done = self.lessons.done(game, command);
        let Some(mut events) = take(game) else {
            if matches!(
                command,
                Command::Unit(_) | Command::Panels(_) | Command::Drill(_) | Command::Tower(_)
            ) {
                self.line.answer(Some((line::missed(), false)));
            }
            return shared.output.sounds.push(Sound::No);
        };
        shared.save.said = None;
        self.teach.goes_on(offered);
        self.teach.right(&mut shared.save.heard, &mut shared.save.told, command);
        self.lessons.end(&mut shared.save.heard, done);
        self.comes = Comes::cut(&before, game.state(), &mut events);
        self.fled = fled(command, &events);
        let mut sounds = self.ear.hear(&events);
        // The first price that climbs is told, once in a save.
        let heard = &mut shared.save.heard;
        let climbs = || line::climbs(game, command).filter(|_| heard.insert("dear".into()));
        // That it can be won now is more than what this brought.
        let words = line::brought(game, command, &events).or_else(climbs);
        let words = words.filter(|_| self.teach.offer(game).is_none());
        self.line.answer(words.map(|words| (words, true)));
        // Income is not seen on the planet: nobody waits for it.
        events.retain(|event| !matches!(event, Event::Income { .. }));
        let after = self.comes.as_ref().map_or(game.state(), Comes::between);
        self.moving = Some(Motion::new(&before, after, &events, shared.still));
        if command == Command::End && game.state().side == PLAYER && game.state().winner.is_none() {
            sounds.push(Sound::Turn);
            if game.is_shared() {
                self.pass(game);
            }
        }
        shared.output.sounds.append(&mut sounds);
        shared.save.note();
        keep(shared);
    }

    fn press(&mut self, shared: &mut Shared, press: Press) {
        if press == Press::End && self.is_late() {
            return;
        }
        let Some(game) = &mut shared.save.playing else { return };
        self.hand.focus = None;
        (self.tapped, self.looks) = (true, false);
        self.line.answer(None);
        let mut back = None;
        let command = match press {
            Press::Close => {
                self.hand = Hand::default();
                None
            }
            Press::Undo => {
                back = Some(game.state().clone());
                self.teach.goes_on(game.answers().forecast.wins);
                game.undo();
                self.comes = None;
                self.fled.clear();
                self.hand = Hand::default();
                keep(shared);
                None
            }
            Press::End => {
                self.hand = Hand::default();
                Some(Command::End)
            }
            Press::Win => {
                self.hand = Hand::default();
                None
            }
            Press::Faster => {
                self.hurry();
                None
            }
            Press::Pause => {
                self.pause.open(shared);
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
            Press::Barter(at) => Some(Command::Barter(at)),
            Press::Skills => {
                self.tree.open(game);
                None
            }
        };
        let chosen = matches!(press, Press::Go(_) | Press::Again(_) | Press::Barter(_));
        self.act(shared, command);
        if press == Press::Win {
            self.give(shared, Command::End, Match::win);
        }
        if press == Press::Skills {
            self.changed = true;
        }
        if let (Some(before), Some(game)) = (back, &shared.save.playing) {
            // Back from a new start it can be the turn of another person.
            if called(&before, PLAYER) != called(game.state(), PLAYER) {
                self.pass(game);
            } else {
                self.moving = Some(Motion::undo(&before, game.state(), shared.still));
            }
        }
        if shared.output.sounds.is_empty() {
            shared.output.sounds.push(if chosen { Sound::Choose } else { Sound::Tap });
        }
    }

    /// The pause has opened: nothing stays in hand, for the match may begin anew.
    fn stop(&mut self) {
        self.hand = Hand::default();
        self.line = Line::default();
        self.hud = Hud::default();
        self.tree = Tree::default();
        (self.moving, self.comes) = (None, None);
        self.focus = None;
        self.changed = true;
    }

    fn view<'a>(&self, game: &'a Match) -> View<'a> {
        let way = if self.covered() || self.waits { Way::Taken } else { Way::Open };
        let (turn, kept) = self.kept;
        let kept = if turn == game.state().turn { kept } else { [None; MOST] };
        View { way, kept, leads: self.lessons.leads(), ..self.hand.view(game) }
    }

    /// The skills or the ring have the screen.
    fn covered(&self) -> bool {
        self.tree.is_open() || self.tree.is_far() || self.talk.speaks()
    }

    /// The ring comes if it is the moment for it, and the planet turns to what it speaks of. True if it does.
    fn talks(&mut self, shared: &Shared) -> bool {
        self.waits = false;
        let Some(stage) = self.stage.as_mut() else { return false };
        if self.tree.is_open() || self.talk.speaks() {
            return false;
        }
        let Some(speech) = self.teach.speech(shared) else {
            // Nobody speaks of what happened midway: once it was seen the planet goes back.
            if self.moving.is_none() && self.comes.is_none() {
                self.talk.free(stage);
            }
            return false;
        };
        let cuts_in = self.hand.chosen.is_some() || shared.save.playing.as_ref().is_some_and(Match::can_undo);
        let moves = self.moving.is_some() || self.comes.is_some() || stage.next() == Some(0.0);
        if moves || self.talk.is_touched() {
            self.waits = true;
            return false;
        }
        self.talk.begin(speech, stage, &Zones::new(&shared.screen));
        self.talk.cuts_in = cuts_in;
        true
    }

    /// It was said. The news lead to the map, or are over with Skip.
    fn heard(&mut self, shared: &mut Shared, speech: Speech) {
        if speech.pages.iter().any(Page::is_news) {
            shared.news = None;
            self.go = self.talk.ended.then_some(Go::Map);
        } else {
            self.teach.heard(shared, speech);
        }
    }

    /// What was done to the pipes. False if it was not for them.
    fn learn(&mut self, shared: &mut Shared, touched: Touched) -> bool {
        match touched {
            Touched::Past => return false,
            Touched::Held => {}
            Touched::Chose => {
                self.changed = true;
                shared.output.sounds.push(Sound::Choose);
            }
            Touched::Refused => shared.output.sounds.push(Sound::No),
            Touched::Learn(command) => self.act(shared, Some(command)),
            Touched::Back => {
                shared.output.sounds.push(Sound::Tap);
                self.close();
            }
        }
        true
    }

    /// Back from the pipes.
    fn close(&mut self) {
        self.tree.close();
        self.changed = true;
    }

    /// What stands on the plate now: the last answer, the key under the finger, help, what is chosen.
    fn says(&self, game: &Match) -> Option<Words> {
        if game.state().winner.is_some() || self.talk.speaks() {
            return None;
        }
        if game.state().side != PLAYER {
            return Some(line::his(game.state()));
        }
        let pressed = || line::pressed(game, &self.hand, self.hud.pressed());
        let offer = || self.teach.offer(game).filter(|_| self.hand.chosen.is_none());
        if self.looks && self.hand.chosen.is_none() {
            return self.line.note().or_else(pressed).or_else(offer);
        }
        // Lying, Win has its corner.
        let waits = self.hand.chosen.is_some() || game.answers().forecast.wins;
        let lesson = || self.lessons.words().filter(|_| !waits);
        // No lesson speaks of it: that of energy would name the wrong thing.
        let ore = || line::dark(game).filter(|_| !waits && line::lacks_ore(game));
        let help = || self.teach.says(self.hand.chosen.is_some()).map(Words::help);
        let first = || !self.tapped && game.kept().is_empty();
        let goal = || first().then(|| line::goal(game));
        let turn = || (!self.tapped && game.is_shared()).then(|| line::turn(game));
        let chosen = || match self.hand.chosen {
            Some(chosen) => Some(line::chosen(game, chosen)),
            None => line::lost(game).or_else(|| line::dark(game)),
        };
        self.line
            .note()
            .or_else(pressed)
            .or_else(turn)
            .or_else(offer)
            .or_else(ore)
            .or_else(lesson)
            .or_else(help)
            .or_else(goal)
            .or_else(chosen)
    }

    /// Where the lesson stands, if it does.
    fn lesson(&self, game: &Match, zones: &Zones) -> Option<kit::column::Place> {
        let shown = !self.covered() && self.lessons.words().is_some_and(|words| self.line.shows(&words));
        self.lessons.place(zones, self.view(game).low(zones)).filter(|_| shown)
    }

    fn on_bar(&self, spot: [i32; 2]) -> bool {
        let Some(stage) = &self.stage else { return false };
        stage.under(spot).is_some_and(|tap| tap.tile.is_none())
            && stage.circle().is_some_and(|circle| Bar::hits(circle, spot))
    }

    /// Whether a unit or a sign is seen there, before the sky: at the rim a target lies over the bar.
    fn hangs(&self, shared: &Shared, tap: Tap) -> bool {
        let (Some(game), Some(stage)) = (&shared.save.playing, &self.stage) else { return false };
        means(game, stage, &self.hand, &self.teach, tap).is_some()
    }

    /// The bar of land, where a finger finds it: in its middle, or as near to it as nothing stands before it.
    fn goal(&self, game: &Match, zones: &Zones) -> Option<Control> {
        if self.covered() || game.state().side != PLAYER || game.state().winner.is_some() {
            return None;
        }
        let [x, y, radius] = self.stage.as_ref()?.circle()?;
        let view = self.view(game);
        let spots = (0..20).map(|i| f64::from(if i % 2 == 0 { -i } else { i + 1 }) * 0.05);
        let mut spots = spots.map(|a| [x + a.sin() * radius, y - a.cos() * radius].map(|at| at as i32));
        let is_free = |[x, y]: &[i32; 2]| {
            let inside = (0..zones.width).contains(x) && (zones.top..zones.height).contains(y);
            inside && self.on_bar([*x, *y]) && !hud::is_key(&view, zones, (*x, *y))
        };
        let [x, y] = spots.find(is_free)?;
        Some(Control { name: word!("goal.name").into(), place: [x - 6, y - 6, 13, 13], on: true })
    }

    /// The rival goes on faster.
    fn hurry(&mut self) {
        if let (Some(watch), Some(stage)) = (&mut self.watch, &mut self.stage) {
            watch.hurry(stage);
        }
    }

    /// What the keys leave is for the planet.
    fn turn(&mut self, zones: &Zones, input: Input) -> Option<Tap> {
        let stage = self.stage.as_mut()?;
        let tap = stage.touch(zones, input);
        if zones.low() && stage.is_dragged() {
            self.looks = true;
            self.line.answer(None);
        }
        tap
    }

    fn tap(&mut self, shared: &mut Shared, tap: Tap) {
        self.changed |= self.moving.take().is_some() || !self.tapped;
        (self.tapped, self.looks) = (true, false);
        let (Some(game), Some(stage)) = (&shared.save.playing, &mut self.stage) else { return };
        if game.state().side != PLAYER || game.state().winner.is_some() {
            return;
        }
        let tile = means(game, stage, &self.hand, &self.teach, tap);
        // What is in hand goes where it can go: that tap is no look at the planet.
        let goes = |at| self.hand.chosen.is_some() && self.hand.stops(game).contains(&at);
        let sees = |at| fog::has(game.state(), at) == Seen::Now;
        if let Some(at) = tile.filter(|at| !goes(*at) && sees(*at)) {
            stage.nearer(at);
        }
        self.hand.focus = None;
        self.hand(shared, tile);
    }

    /// The tile below a finger that lifts.
    fn under(&self, shared: &Shared, zones: &Zones, input: Input) -> Option<TileId> {
        let Input::Release { x, y, .. } = input else { return None };
        let (game, stage) = (shared.save.playing.as_ref()?, self.stage.as_ref()?);
        let (x, y) = zones.pixel(x, y);
        means(game, stage, &self.hand, &self.teach, stage.under([x, y])?)
    }

    /// The hand taps a tile, or the sky.
    fn hand(&mut self, shared: &mut Shared, tile: Option<TileId>) {
        let Some(game) = &shared.save.playing else { return };
        let before = self.hand.chosen;
        let buys = self.hand.buying.is_some();
        let sends = self.hand.unit(game).is_some_and(|(_, side, _)| side == PLAYER);
        let sent = self.hand.unit(game).filter(|_| sends).map(|(from, ..)| from);
        let command = self.hand.tap(game, tile);
        match (before, self.hand.chosen) {
            _ if command.is_some() => {}
            _ if buys && tile.is_some() => shared.output.sounds.push(Sound::No),
            (before, Some(now)) if before != Some(now) => shared.output.sounds.push(Sound::Choose),
            // The unit cannot go there.
            (Some(Chosen::Unit(from)), None) if sends && tile.is_some_and(|at| at != from) => {
                shared.output.sounds.push(Sound::No);
            }
            _ => {}
        }
        let last = self.line.note();
        self.line.answer(None);
        if command.is_none() {
            let now = self.hand.chosen;
            self.teach.tapped(game, tile, before, now);
            // The second tap on a thing only puts it away.
            let again = |at: &TileId| {
                now.is_none() && [Some(Chosen::Unit(*at)), Some(Chosen::Tile(*at))].contains(&before)
            };
            // On a rival's unit it is the same tap once more, and gets the same answer.
            let theirs = |at: TileId| game.state().tiles[at].unit.is_some_and(|unit| unit.side != PLAYER);
            let twice = before.filter(|_| tile.is_some_and(|at| again(&at) && theirs(at)));
            let tile = tile.filter(|at| !again(at));
            self.line.answer(match tile {
                None if let Some(foe) = twice => {
                    Some((last.unwrap_or_else(|| line::chosen(game, foe)), true))
                }
                Some(_) if buys => Some((line::missed(), false)),
                _ => tile.and_then(|at| line::tapped(game, sent, at, now.is_some())),
            });
        }
        self.act(shared, command);
    }

    fn key(&mut self, shared: &mut Shared, key: Key) {
        let Some(game) = &shared.save.playing else { return };
        let own = game.state().side == PLAYER && game.state().winner.is_none();
        match key {
            Key::Next | Key::Accept if self.tree.is_open() => {
                let touched = if key == Key::Next { self.tree.next_skill() } else { self.tree.learn(game) };
                self.learn(shared, touched);
            }
            Key::Left | Key::Right | Key::Up | Key::Down if self.tree.is_open() => {
                let touched = self.tree.go(key);
                self.learn(shared, touched);
            }
            Key::Undo | Key::End if self.tree.is_open() => {}
            Key::Undo if own && self.hand.chosen.is_some() => self.press(shared, Press::Close),
            Key::Undo if own && game.can_undo() => self.press(shared, Press::Undo),
            Key::End if own => self.press(shared, Press::End),
            Key::Next if own => self.next(shared),
            Key::Accept if own => {
                if let Some(focus) = self.focus {
                    Place::press(self, shared, focus);
                }
            }
            Key::Accept | Key::End => self.hurry(),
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

    /// The focus goes through the controls that can be pressed: tiles first, then keys.
    fn next(&mut self, shared: &Shared) {
        let controls = self.controls(shared);
        let from = self.focus.map_or(0, |last| last + 1);
        self.focus = (from..controls.len()).chain(0..controls.len()).find(|at| controls[*at].on);
        let (Some(game), Some(stage)) = (&shared.save.playing, &mut self.stage) else { return };
        let stops = controls::stops(game, &self.hand);
        let zones = Zones::new(&shared.screen);
        self.hand.focus = self.focus.and_then(|at| stops.get(at)).map(|stop| stop.at);
        let mut key = None;
        if let Some(at) = self.hand.focus {
            stage.turn_to(at);
        } else if let Some(at) = self.focus {
            let (x, y) = controls[at].finger(&shared.screen);
            key = Some(zones.pixel(x, y));
        }
        self.hud.point(&self.view(game), &zones, key);
        self.changed = true;
    }

    /// A tile is pressed by its name or by a key, wherever it lies.
    fn choose(&mut self, shared: &mut Shared, at: TileId) {
        (self.tapped, self.looks) = (true, false);
        if let Some(stage) = &mut self.stage {
            stage.turn_to(at);
        }
        self.hand.focus = None;
        self.hand(shared, Some(at));
    }

    /// The tiles that rivals took in their turn, until the first tap.
    fn taken(&self, game: &Match) -> Vec<TileId> {
        let lost = lost::open(game).filter(|_| !self.tapped);
        lost.map_or(Vec::new(), |lost| lost.land.clone())
    }

    /// The planet of this moment. True if it is another picture than before.
    fn planet(&mut self, game: &Match, seconds: f64, room: Room, still: bool) -> bool {
        self.changed |= self.moving.as_mut().is_some_and(|motion| motion.step(seconds));
        let named = self.hud.named();
        self.changed |= std::mem::replace(&mut self.hand.named, named) != named;
        let marks = self.changed.then(|| {
            let mut marks = self.hand.marks(game);
            marks.realm.extend(self.taken(game));
            marks
        });
        let Some(stage) = &mut self.stage else { return false };
        // What is to come midway brings its colours with it.
        if self.comes.is_none() {
            self.changed |= stage.recolour(game.scenery().home.colours);
        }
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
        let size = room.screen();
        if self.ghost.as_ref().is_some_and(|(last, p)| *last == what && (p.width, p.height) == size) {
            return false;
        }
        stage.step(seconds, room, still);
        let mut marks = self.hand.marks(game);
        marks.reach = self.hand.guards(game, Some(what)).into_iter().map(|(at, _)| at).collect();
        self.ghost = Some((what, ghost(stage, game.state(), &with, &marks, room, still)));
        true
    }

    /// What happens midway comes once all else stands still: the planet turns there first.
    fn midway(&mut self, shared: &mut Shared) {
        let Some(stage) = self.stage.as_mut().filter(|_| self.moving.is_none()) else { return };
        let Some(comes) = self.comes.take() else { return };
        if let Some(at) = comes.place() {
            self.talk.leaves(stage.heads());
            stage.turn_to(at);
        }
        shared.output.sounds.append(&mut self.ear.hear(comes.events()));
        self.moving = Some(comes.motion(shared.still));
        self.changed = true;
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
        let settings = &shared.save.settings;
        watch.step(game, stage, seconds, (settings.rival, settings.follow), shared.still);
        shared.output.soft.append(&mut watch.sounds);
        if his(game) {
            return true;
        }
        self.comes = self.watch.take().and_then(|watch| watch.comes);
        (self.tapped, self.looks) = (false, false);
        self.changed = true;
        if game.winner().is_none() {
            shared.output.sounds.push(Sound::Turn);
        }
        // That it can be won now is more than what was lost.
        let news = line::news(game).filter(|_| self.teach.offer(game).is_none());
        self.line.answer(news.map(|words| (words, true)));
        if game.is_shared() && game.winner().is_none() {
            self.pass(game);
        }
        keep(shared);
        false
    }
}

/// From where to where each base of a rival went, and where a realm that was cut has its second one.
fn fled(command: Command, events: &[Event]) -> Vec<(Side, [TileId; 2])> {
    let (Command::Move { to: from, .. } | Command::Beyond { at: from, .. }) = command else {
        return Vec::new();
    };
    let way = |event: &Event| match *event {
        Event::BaseMoved { to, side, .. } | Event::BaseFounded { at: to, side } => Some((side, [from, to])),
        _ => None,
    };
    events.iter().filter_map(way).filter(|(side, _)| *side != PLAYER).collect()
}

/// Where the plate of the goal begins if it lies over the planet as a match opens: in a low window. Where several people
/// play, the first turn shows everybody instead.
fn covers(game: &Match, zones: &Zones) -> Option<i32> {
    let words = line::goal(game);
    let told = Told { name: &words.name, words: &words.text, ..Told::default() };
    (zones.low() && !game.is_shared()).then(|| Hand::default().view(game).plate(zones, &told)[1])
}

/// Hands the text to keep to the shell.
/// The tile a tap means: that of the ready unit or the sign seen there, else the ground.
fn means(game: &Match, stage: &Stage, hand: &Hand, teach: &Teach, tap: Tap) -> Option<TileId> {
    let mut signs = signs::signs(game, hand, None);
    teach.first(game, &mut signs);
    // Behind the body of the chosen unit may lie where it is to go.
    let goes = tap.tile.is_some_and(|at| hand.stops(game).contains(&at));
    let hides = |at: &TileId| goes && hand.chosen == Some(Chosen::Unit(*at));
    let ready = signs::ready(stage, game, &signs, teach.high(), tap.spot).filter(|at| !hides(at));
    let hangs = || signs::hangs(stage, &signs, teach.high(), tap.spot).filter(|_| !goes);
    let missed = || signs::missed(stage, game, tap.spot).filter(|_| !goes);
    ready.or_else(hangs).or_else(missed).or(tap.tile)
}

fn keep(shared: &mut Shared) {
    shared.output.save = Some(shared.save.to_string());
}

/// The planet with something that is not there yet: its night is shade, its light is out.
fn ghost(stage: &mut Stage, now: &State, with: &State, marks: &Marks, room: Room, still: bool) -> Picture {
    let mut painted = |state: &State| {
        stage.show(state, marks);
        stage.step(0.0, room, still);
        let (width, height) = room.screen();
        let mut picture = Picture::new(width, height, Tone::Glacier);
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
        self.talk.count(input);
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
                Ended::Go(go) => self.go = Some(go),
                Ended::Pause => self.pause.open(shared),
            }
            return;
        }
        if !open && self.tree.is_open() && input == Input::Key(Key::Back) {
            return self.close();
        }
        match self.pause.input(shared, input) {
            Paused::Past => {}
            held @ (Paused::Held | Paused::Again) => {
                if !open {
                    self.stop();
                }
                self.changed = true;
                let runs = shared.save.playing.as_ref().is_some_and(|game| game.winner().is_none());
                if self.ending.is_some() && runs {
                    self.again(shared);
                }
                let fresh = shared.save.playing.as_ref().is_some_and(|game| game.kept().is_empty());
                if held == Paused::Again || fresh && !self.teach.is_fresh() {
                    self.teach = Teach::of(shared);
                    self.talk.stop();
                }
                let shares = shared.save.playing.as_ref().filter(|game| game.is_shared());
                if let Some(game) = shares.filter(|_| held == Paused::Again) {
                    self.pass(game);
                }
                return;
            }
            Paused::Go(go) => {
                self.go = Some(go);
                return;
            }
        }
        if self.talk.speaks() {
            if self.talk.lifts(input) && hud::is_pause(&zones, input) {
                self.pause.open(shared);
                self.stop();
                shared.output.sounds.push(Sound::Tap);
                return;
            }
            let beside = self.talk.is_beside(&zones, input);
            // In the middle of a turn a tap on the board is meant for the board.
            if self.talk.cuts_in
                && beside
                && self.talk.lifts(input)
                && let Some(at) = self.under(shared, &zones, input)
                && let Some(speech) = self.talk.leave()
            {
                self.changed = true;
                self.heard(shared, speech);
                if let Some(stage) = &mut self.stage {
                    self.talk.free(stage);
                }
                return self.hand(shared, Some(at));
            }
            // He says how the planet is turned: who does it at once has understood.
            if let Some(press) = self.talk.is_shown(&zones, input)
                && let Some(speech) = self.talk.leave()
            {
                self.changed = true;
                self.talk.stay();
                self.heard(shared, speech);
                self.turn(&zones, press);
                self.turn(&zones, input);
                return self.teach.dragged(&mut shared.save.heard);
            }
            let said = self.talk.input(shared, &zones, input);
            if let Some(stage) = &mut self.stage {
                self.talk.look(stage, &zones);
            }
            if let Some(speech) = said {
                self.changed = true;
                // A tap on what he speaks of ends his last word and chooses it.
                let on = |at: &TileId| beside && self.under(shared, &zones, input) == Some(*at);
                let at = speech.at.last().copied().flatten().filter(on);
                self.heard(shared, speech);
                if let Some(stage) = &mut self.stage {
                    self.talk.free(stage);
                }
                if at.is_some() {
                    self.hand(shared, at);
                }
            }
            return;
        }
        let Some(game) = &shared.save.playing else { return };
        // The planet is on its way back: a tap brings it at once, and does nothing else.
        if self.tree.is_far() && !self.tree.is_open() {
            if matches!(input, Input::Press { .. } | Input::Key(_)) {
                self.tree.hurry();
            }
            return;
        }
        if self.tree.is_open() && !matches!(input, Input::Key(_)) {
            let touched = self.tree.touch(game, &zones, input);
            if self.learn(shared, touched) {
                return;
            }
        }
        if !self.covered()
            && let Some(stage) = &mut self.stage
            && input == Input::Key(Key::Whole)
        {
            stage.whole();
            if let Some(watch) = &mut self.watch {
                watch.touch(stage, input, None);
            }
            return;
        }
        if let Input::Key(key) = input {
            return self.key(shared, key);
        }
        let Some(game) = &shared.save.playing else { return };
        // The planet behind a lesson cannot be seen, so nothing there is chosen. It can be turned.
        let lesson = self.lesson(game, &zones);
        let is_seen = |[x, y]: [i32; 2]| {
            lesson.is_none_or(|[left, top, width, height]| {
                !(left..left + width).contains(&x) || !(top..top + height).contains(&y)
            })
        };
        let touch = self.hud.touch(&self.view(game), &zones, input);
        let tile = match input {
            Input::Hover { x, y } | Input::Press { x, y, .. } | Input::Move { x, y, .. }
                if touch == Touch::Past =>
            {
                let (x, y) = zones.pixel(x, y);
                self.stage.as_ref().filter(|_| is_seen([x, y])).and_then(|stage| stage.under([x, y])?.tile)
            }
            _ => None,
        };
        let aim = self.hand.aims(game, tile);
        self.changed |= std::mem::replace(&mut self.hand.aim, aim) != aim;
        match touch {
            Touch::Tap(press) => self.press(shared, press),
            Touch::Held => {
                if let (Input::Release { .. }, Some(press)) = (input, self.hud.refused()) {
                    shared.output.sounds.push(Sound::No);
                    self.teach.wrong(Missed::Key(press));
                    self.line.answer(line::refused(game, &self.hand, press).map(|words| (words, false)));
                }
            }
            Touch::Past => {
                let tap = self.turn(&zones, input);
                if self.stage.as_ref().is_some_and(Stage::is_dragged) {
                    self.teach.dragged(&mut shared.save.heard);
                }
                if let (Some(watch), Some(stage)) = (&mut self.watch, &mut self.stage) {
                    watch.touch(stage, input, tap);
                } else if tap.is_some_and(|tap| self.on_bar(tap.spot) && !self.hangs(shared, tap)) {
                    // The goal says itself in words.
                    self.line.answer(shared.save.playing.as_ref().map(|game| (line::goal(game), true)));
                    shared.output.sounds.push(Sound::Tap);
                } else if let Some(tap) = tap.filter(|tap| is_seen(tap.spot)) {
                    self.tap(shared, tap);
                }
            }
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        self.ready(shared);
        if let Some(stage) = &mut self.stage {
            stage.keep_north(shared.save.settings.north);
        }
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
                stage.draw(picture);
                ending.draw(picture, stage, &zones, still);
            }
            return Frame { fresh, next: ending.next(shared, stage), go: self.go.take() };
        }
        // After its last picture comes the rival or the end.
        let acts = !paused && self.moving.is_some();
        let watches = !paused && !acts && self.rival(shared, seconds);
        if !paused && !watches {
            self.midway(shared);
        }
        let Some(game) = &shared.save.playing else {
            return Frame { go: Some(Go::Map), ..Frame::default() };
        };
        let beat = |time: f64| (time * BEAT + 1e-6).floor();
        let before = beat(self.time);
        self.time += seconds;
        let flies = !paused && self.tree.fly(seconds, still);
        let near = self.pause.room(&zones);
        if let Some(stage) = &mut self.stage {
            stage.clears(Room::of(&zones), || covers(game, &zones));
        }
        // Far away it lies as it lay in the match, so that has to be known first.
        if self.tree.is_far() && self.stage.as_ref().is_some_and(|stage| stage.air().is_none()) {
            self.planet(game, 0.0, near, still);
        }
        let room = self.tree.room(game, self.stage.as_ref(), &zones, near);
        let mut fresh = self.planet(game, seconds, room, still) || flies;
        if !paused && !watches && self.talks(shared) {
            fresh |= self.planet(game, 0.0, room, still);
        }
        if !paused && std::mem::take(&mut self.lands) {
            self.land(game, &zones);
            fresh |= self.planet(game, 0.0, room, still);
        }
        fresh |= self.talk.step(&mut shared.output, seconds, still);
        fresh |= shared.stale || self.changed || self.moved || (!still && beat(self.time) != before);
        if self.changed {
            self.lessons.changed();
        }
        self.changed = false;
        let calm = !paused && !watches && !self.waits && !self.covered() && self.moving.is_none();
        if calm && game.state().side == PLAYER {
            fresh |= self.lessons.look(game, &shared.save);
            // The goal comes first, the lesson after it.
            if !self.tapped
                && !game.is_shared()
                && game.kept().is_empty()
                && !std::mem::replace(&mut self.aimed, true)
            {
                self.line.goal(line::goal(game));
            }
            // Only before the first tap of a turn: later it would turn under his fingers.
            let turns = zones.upright && !self.tapped;
            let place = self.lessons.place(&zones, self.view(game).low(&zones)).filter(|_| turns);
            if let (Some([_, top, ..]), Some(stage)) = (place, &mut self.stage)
                && let Some(at) = self.lessons.turns_to()
            {
                stage.bring(at, talk::above(&zones, top));
            }
        }
        if !paused {
            fresh |= self.tree.step(game, &zones, seconds, still);
            shared.output.sounds.append(&mut self.tree.sounds);
        }
        let view = self.view(game);
        if !paused {
            moves |= self.hud.step(&view, &zones, seconds, still);
            if let Some(kept) = view.keeps(&zones) {
                self.kept = (game.state().turn, kept);
            }
        }
        // Who reads him is not lost.
        fresh |= self.teach.step(game, if self.talk.speaks() { 0.0 } else { seconds });
        self.line.step(seconds);
        fresh |= self.line.show(self.says(game));
        let low = view.low(&zones);
        let taught = self.lesson(game, &zones);
        if taught.is_some() {
            fresh |= self.lessons.step(seconds, &zones, low, still);
        }
        self.hud.comes = self.moving.as_ref().and_then(Motion::comes);
        let rival = Some(game.state().side).filter(|side| *side != PLAYER);
        moves |= !paused && self.sky.step(rival, seconds, still);
        // His edge grows and his way lies there longer and longer.
        fresh |= moves || watches;
        self.moved = moves;
        if fresh && let Some(stage) = &self.stage {
            if self.tree.is_far() {
                picture.clear(stage.sky());
            }
            match &self.ghost {
                _ if self.tree.is_ball() => {}
                Some((_, ghost)) => picture.clone_from(ghost),
                None => stage.draw(picture),
            }
            if paused {
                if game.winner().is_none() {
                    view.draw_goal(picture, stage);
                }
                self.pause.draw(picture, shared, &zones);
            } else if self.tree.is_far() {
                self.tree.draw_night(picture, stage, &zones);
                self.tree.draw(picture, game, &zones);
            } else {
                self.sky.draw(picture, stage);
                if !self.talk.speaks() {
                    view.draw_goal(picture, stage);
                }
                let mut signs = signs::signs(game, &self.hand, self.hud.pressed());
                self.teach.first(game, &mut signs);
                // Nothing is bought while the pipes stand there, and no more than three things are hinted at.
                signs.retain(|sign| !self.talk.speaks() || self.talk.is_about(sign.at));
                let motion = self.moving.as_ref().or(self.watch.as_ref().and_then(Watch::motion));
                let hops = motion.map_or(Vec::new(), Motion::hops);
                // No other ore calls while one comes.
                signs.retain(|sign| {
                    hops.is_empty() || sign.name != "ore" && !hops.iter().any(|(at, _)| *at == sign.at)
                });
                let own = colour(game.state(), PLAYER);
                signs.extend(hops.into_iter().map(|(at, up)| Sign::ore(at, up, own)));
                // The base itself flies there first.
                for &(side, ends) in self.fled.iter().filter(|_| self.moving.is_none()) {
                    rival::way(picture, stage, called(game.state(), side), ends, rival::STONES);
                }
                if let (Some(to), Some((from, side, _))) = (self.hand.aim, self.hand.unit(game)) {
                    rival::trail(
                        picture,
                        stage,
                        game.state(),
                        called(game.state(), side),
                        &motion::way(game.state(), from, to, side),
                    );
                }
                signs::draw(
                    picture,
                    stage,
                    game.state(),
                    &signs,
                    (!still && !self.talk.speaks()).then_some(beat(self.time) as u32),
                    self.teach.high(),
                );
                if let Some(watch) = &self.watch {
                    watch.draw_way(picture, stage);
                }
                if self.talk.speaks() {
                    hud::draw_pause(picture, &zones);
                } else {
                    self.hud.draw(picture, &view, &zones);
                }
                if taught.is_some() {
                    self.lessons.draw(picture, &zones, low);
                } else if !self.covered() {
                    self.line.draw(picture, |told| view.plate(&zones, told));
                }
                self.hud.draw_keys(picture, &view, &zones);
                self.talk.draw(picture, &zones, still);
                if let Some(watch) = &self.watch {
                    watch.draw_edge(picture, still);
                    let [_, plate, ..] =
                        view.plate(&zones, &Told { words: line::theirs(), ..Told::default() });
                    watch.draw_learnt(picture, &zones, plate);
                }
            }
        }
        let waits = match () {
            () if !paused && game.winner().is_some() => Some(0.0),
            () if moves || watches || acts => Some(1.0 / 60.0),
            () => None,
        };
        let planet = self.stage.as_ref().filter(|_| !paused).and_then(Stage::next);
        let lesson = self.lessons.next(&zones, low).filter(|_| taught.is_some());
        let parts =
            [self.tree.next(), self.teach.next(game), self.line.next(), self.talk.next(shared), lesson];
        let parts = parts.into_iter().filter(|_| !paused);
        let next =
            [waits, planet, self.pause.next(still)].into_iter().chain(parts).flatten().reduce(f64::min);
        Frame { fresh, next, go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        match &shared.save.playing {
            _ if self.pause.is_open() => self.pause.controls(&zones),
            _ if let Some(ending) = &self.ending => ending.controls(&zones),
            _ if self.talk.speaks() => self.talk.controls(&zones),
            Some(game) if self.tree.is_open() => self.tree.controls(game, &zones),
            Some(game) => {
                let tiles =
                    |stage| controls::tiles(controls::stops(game, &self.hand), game.state().n, stage, &zones);
                let mut controls = self.stage.as_ref().map_or(Vec::new(), tiles);
                controls.extend(self.hud.controls(&self.view(game), &zones));
                controls.extend(self.goal(game, &zones));
                controls
            }
            None => Vec::new(),
        }
    }

    fn press(&mut self, shared: &mut Shared, control: usize) {
        let held = self.pause.is_open() || self.ending.is_some() || self.talk.speaks();
        let playing = shared.save.playing.as_ref().filter(|_| !held);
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

    fn reword(&mut self, _shared: &Shared, again: bool) {
        if self.begin.is_some() {
            return;
        }
        self.teach.reword(again);
        self.talk.again();
        self.line = Line::default();
        // A lost end begins once more, a won match is not kept: from there it goes to the map.
        self.ending = None;
        self.changed = true;
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        let zones = Zones::new(&shared.screen);
        match &shared.save.playing {
            _ if self.pause.is_open() => self.pause.said(),
            _ if let Some(ending) = &self.ending => ending.said(&zones),
            Some(game) => {
                let focus = self.focus.and_then(|at| self.controls(shared).get(at).map(|c| c.name.clone()));
                let focus = focus.unwrap_or_else(|| self.tree.said(game));
                let mut said = vec![focus];
                said.extend(controls::said(game, &self.hand));
                said.extend(self.line.said());
                said.extend(self.talk.said());
                said
            }
            None => Vec::new(),
        }
    }

    #[cfg(test)]
    fn stands(&mut self) -> Option<&mut Stage> {
        self.stage.as_mut()
    }
}
