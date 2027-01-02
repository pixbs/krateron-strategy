//! One match: whose turn, undo, rivals, what the screen asks at every moment. Draws nothing.

use std::cell::{Cell, OnceCell};
use std::collections::{BTreeSet, VecDeque};

use planet::Home;
use planet::build::world::{Look, Looks, Race};
use rivals::Mind;
use rules::{
    Command, Cover, Event, Forecast, Free, Goal, Level, Logic, Purchase, Rank, Realm, Refusal, Rival, Side, Skill, State,
    Tile, TileId, Unit, Useful, apply, forecast, go_on, is_whole, learnable, living, needs, planets, price,
    range, reach, realms, useful,
};

use crate::achievements::Feats;
use crate::free::scenery;
use crate::place::Shared;
use crate::week;

/// Who holds the device.
pub const PLAYER: Side = Side::Red;
/// Ore that Easier adds.
pub(crate) const EASIER: i32 = 5;

/// How a match looks: each side, and the planet they stand on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Scenery {
    pub looks: Looks,
    pub home: Home,
}

impl Scenery {
    /// With the look that the player has chosen.
    pub fn with(mut self, own: Look) -> Self {
        self.looks[PLAYER as usize] = own;
        self
    }
}

thread_local! {
    /// The side whose person holds the device. What the match calls red is this side.
    static HOLDS: Cell<Side> = const { Cell::new(Side::Red) };
}

/// Red and this side change places.
fn swapped(side: Side, holds: Side) -> Side {
    match side {
        _ if side == holds => Side::Red,
        Side::Red => holds,
        _ => side,
    }
}

/// The side as all people at the table call it.
pub(crate) fn called(side: Side) -> Side {
    swapped(side, HOLDS.get())
}

/// Who sits at a table of free play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Chair {
    pub side: Side,
    /// 1 to 3. None: a person.
    pub sharp: Option<u32>,
    pub look: Look,
}

/// A match that was set up at a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Chairs {
    pub all: Vec<Chair>,
    pub home: Home,
    /// Percent of the land that wins.
    pub land: u32,
}

impl Chairs {
    fn rivals(&self) -> Vec<Rival> {
        let rival = |chair: &Chair| {
            let (logic, hostility) =
                [(Logic::Random, 30), (Logic::Short, 40), (Logic::Greedy, 50)][chair.sharp? as usize - 1];
            Some(Rival { side: chair.side, hostility, logic })
        };
        self.all.iter().filter_map(rival).collect()
    }

    pub fn looks(&self) -> Looks {
        let mut looks = Looks::default();
        self.all.iter().for_each(|chair| looks[chair.side as usize] = chair.look);
        looks
    }

    fn scenery(&self) -> Scenery {
        Scenery { looks: self.looks(), home: self.home }
    }

    /// Each place keeps its colour, however many play: the sides of a level become those of the table.
    pub fn seat(&self, state: &mut State) {
        let from = state.sides.clone();
        let to: Vec<Side> = self.all.iter().map(|chair| chair.side).collect();
        let seat = |side: &mut Side| {
            if let Some(to) = from.iter().position(|one| one == side).and_then(|at| to.get(at)) {
                *side = *to;
            }
        };
        for tile in &mut state.tiles {
            tile.side.iter_mut().chain(tile.unit.as_mut().map(|unit| &mut unit.side)).for_each(seat);
        }
        state.sides.iter_mut().for_each(seat);
    }

    fn people(&self) -> Vec<Side> {
        self.all.iter().filter(|chair| chair.sharp.is_none()).map(|chair| chair.side).collect()
    }
}

/// How a match begins, besides its level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Terms {
    /// Set up at a table.
    pub chairs: Option<Chairs>,
    pub hard: bool,
    /// With 5 more ore for the player.
    pub easier: bool,
    /// What the player can learn. None: what the level says.
    pub found: Option<Vec<Skill>>,
    pub scenery: Scenery,
}

pub struct Match {
    level: u32,
    terms: Terms,
    rivals: Vec<Rival>,
    state: State,
    commands: Vec<Command>,
    /// Which of them ended a turn with the goal met, and went on.
    passed: Vec<usize>,
    /// How many commands were given before this turn.
    begun: usize,
    tally: Tally,
    /// What was there before each command of this turn. Empty while a rival thinks.
    undo: Vec<(State, Tally)>,
    /// The rival whose turn it is.
    mind: Option<Mind>,
    ahead: VecDeque<Ahead>,
    lost: Lost,
    /// How many skills the player knew at the start.
    knew: usize,
    /// A rival has held enough land at the end of his turn.
    late: bool,
    pub(crate) feats: Feats,
    /// The match that was left for this one, until the first turn is over.
    before: Option<Box<Match>>,
    answers: OnceCell<Answers>,
    /// The sides that people play, if it is more than one person.
    people: Vec<Side>,
    /// The device goes to the person of this side.
    waits: Option<Side>,
}

/// What a rival has chosen but not done yet.
pub struct Ahead {
    pub command: Command,
    pub events: Vec<Event>,
    /// The state after it.
    pub next: State,
}

/// What the end tells of a match, besides the units taken and lost that `State` counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// The player's turns that are over.
    pub turns: u32,
    /// How many they were when the goal was first met and the player went on.
    pub met: Option<u32>,
    /// The player's bases that were taken.
    pub bases: u32,
    /// The player's units that went dark.
    pub dark: u32,
    /// Units bought, by side.
    pub bought: [u32; 4],
    /// What the player had not spent when the last own turn ended.
    pub ore: i32,
}

/// What the player lost since the end of the last own turn, units that went dark at that end included.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lost {
    pub units: Vec<TileId>,
    /// Those of them that went dark.
    pub dark: Vec<TileId>,
    /// Those of them that fell with their land: it was cut off and had no room for a base.
    pub cut_off: Vec<TileId>,
    /// Each tile that a rival took, what stood there, and his unit.
    pub taken: Vec<(TileId, Tile, Unit)>,
    pub land: Vec<TileId>,
    /// From where to where.
    pub bases: Vec<(TileId, TileId)>,
    /// The base of a part that was cut off.
    pub cut: Option<TileId>,
    /// Own land that spires grew on.
    pub grown: Vec<TileId>,
    /// No loss of one's own: a base that land of a rival without one founded by itself.
    pub founded: Option<TileId>,
}

/// All a screen asks about one state, for the side whose turn it is.
pub struct Answers {
    pub useful: Useful,
    pub forecast: Forecast,
    /// Units that go dark if the turn ends now.
    pub dark: Vec<TileId>,
    /// Drills that stand still if the turn ends now.
    pub idle: Vec<TileId>,
    pub realms: Vec<Holding>,
    /// By tile, None where no unit stands.
    ways: Vec<Option<Ways>>,
}

/// A realm and what each thing the side can buy costs there.
pub struct Holding {
    pub realm: Realm,
    pub prices: Vec<(Purchase, i32)>,
}

/// What can be bought once a skill is learnt.
const OPENS: [(Skill, Purchase); 6] = [
    (Skill::Rank2, Purchase::Rank2),
    (Skill::Rank3, Purchase::Rank3),
    (Skill::Panels, Purchase::Panels),
    (Skill::Drill, Purchase::Drill),
    (Skill::Tower, Purchase::Tower),
    (Skill::High, Purchase::High),
];

/// The level with this number, `Level::id`: one of these or a planet of the map.
pub fn find(levels: &[Level], number: u32) -> Option<&Level> {
    levels.iter().chain(planets()).find(|level| level.id == number)
}

/// The level as it is played, hard or not.
pub fn played(level: &Level, hard: bool) -> &Level {
    level.hard.as_deref().filter(|_| hard).unwrap_or(level)
}

/// Begins a match: it stands in `Shared::save`, and its text is handed out. False if no level has this number.
/// `easier`: with 5 more ore.
pub(crate) fn begin(shared: &mut Shared, number: u32, hard: bool, easier: bool) -> bool {
    let Some(level) = find(&shared.levels, number) else { return false };
    // On a planet of the map the player can learn what was found. The list in its file is the least it needs.
    let found = level.hard.is_some().then(|| {
        let mut found = shared.save.found();
        found.extend(learnable(&played(level, hard).first, PLAYER));
        found.sort_unstable();
        found.dedup();
        found
    });
    let scenery = match Free::of(number) {
        Some(_) => shared.save.free_scenery(level),
        None => scenery(played(level, hard)).with(shared.save.look),
    };
    let chairs = shared.chairs.clone().filter(|_| Free::of(number).is_some());
    let game = Match::with(level, Terms { chairs, hard, easier, found, scenery });
    shared.save.put(game);
    shared.save.told = Some(BTreeSet::new());
    shared.output.save = Some(shared.save.to_string());
    true
}

/// Whether this level has the thing for the player, at once or once it is learnt.
pub fn knows(state: &State, what: Purchase) -> bool {
    state.allow.contains(&what) || opened(state, PLAYER, what)
}

/// Energy is taught with the first thing that gives or takes it. In the levels of 1.1 rank 2 came before it.
pub fn knows_energy(state: &State) -> bool {
    let bought = [Purchase::Panels, Purchase::Drill].iter().any(|&what| knows(state, what));
    bought || opened(state, PLAYER, Purchase::Rank2)
}

/// Whether a skill that this side can learn opens the thing.
fn opened(state: &State, side: Side, what: Purchase) -> bool {
    OPENS.iter().any(|(by, opens)| *opens == what && learnable(state, side).contains(by))
}

/// What the side to move can buy at all: R-SKL-02.
fn things(state: &State) -> Vec<Purchase> {
    let free = |what: &Purchase| !opened(state, state.side, *what);
    let mut things: Vec<Purchase> = state.allow.iter().copied().filter(free).collect();
    let learnt = OPENS.iter().filter(|(by, _)| state.learnt[state.side as usize].contains(by));
    things.extend(learnt.map(|(_, opens)| opens));
    things
}

/// Where a unit can go. For a rival's unit: on its next turn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ways {
    /// Its own land.
    pub walk: Vec<TileId>,
    pub claim: Vec<TileId>,
    /// A unit or something built by another side is gone after that.
    pub fight: Vec<TileId>,
    /// Tiles it gets to that stay closed, and the rank they ask for: None lets nobody in.
    pub closed: Vec<(TileId, Option<Rank>)>,
}

impl Match {
    /// The same level begins the same match each time.
    pub fn start(level: &Level) -> Match {
        Match::with(level, Terms { scenery: scenery(level), ..Terms::default() })
    }

    /// The level with 5 more ore for the player.
    pub fn easier(level: &Level) -> Match {
        Match::with(level, Terms { easier: true, scenery: scenery(level), ..Terms::default() })
    }

    pub(crate) fn with(level: &Level, mut terms: Terms) -> Match {
        let Level { rivals, first, .. } = played(level, terms.hard);
        let (mut state, mut rivals, mut people) = (first.clone(), rivals.clone(), Vec::new());
        HOLDS.set(Side::Red);
        if let Some(chairs) = &terms.chairs {
            (rivals, people, terms.scenery) = (chairs.rivals(), chairs.people(), chairs.scenery());
            people.retain(|_| chairs.people().len() > 1);
            chairs.seat(&mut state);
            state.goal = Goal::Land { percent: chairs.land, turns: 3 };
        }
        if terms.easier {
            let State { tiles, stores, .. } = &mut state;
            let own = stores.iter_mut().filter(|(at, _)| tiles[**at].side == Some(PLAYER));
            own.for_each(|(_, store)| store.ore += EASIER);
        }
        if let Some(found) = &terms.found {
            state.own_skills[PLAYER as usize] = Some(found.clone());
        }
        let mut new = Match {
            knew: state.learnt[PLAYER as usize].len(),
            level: level.id,
            terms,
            rivals,
            state,
            commands: Vec::new(),
            passed: Vec::new(),
            begun: 0,
            tally: Tally::default(),
            undo: Vec::new(),
            mind: None,
            ahead: VecDeque::new(),
            lost: Lost::default(),
            late: false,
            feats: Feats::default(),
            before: None,
            answers: OnceCell::new(),
            waits: people.first().copied(),
            people,
        };
        new.begin();
        new
    }

    /// From the start of its level. Undo in the first turn leads back to where it was left.
    pub fn again(&mut self, level: &Level) {
        if !self.commands.is_empty() {
            let left = std::mem::replace(self, Match::with(level, self.terms.clone()));
            self.before = Some(Box::new(left));
        }
    }

    /// `Level::id`.
    pub fn level(&self) -> u32 {
        self.level
    }

    /// Whether it is a try on the weekly planet.
    pub(crate) fn is_try(&self) -> bool {
        week::of(self.level).is_some()
    }

    pub(crate) fn is_won(&self) -> bool {
        self.winner() == Some(PLAYER)
    }

    pub(crate) fn is_hard(&self) -> bool {
        self.terms.hard
    }

    pub(crate) fn terms(&self) -> &Terms {
        &self.terms
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub(crate) fn scenery(&self) -> Scenery {
        self.terms.scenery
    }

    /// The race of the first rival. Without one the planet is all basalt.
    pub(crate) fn opponent(&self) -> Race {
        self.rivals
            .first()
            .map_or(Race::Basalt, |rival| self.terms.scenery.looks[rival.side as usize].buildings)
    }

    /// Who has won. A player without a base gets no turn any more and never comes back: that is a loss, and nobody has
    /// to watch the rivals until one of them is left.
    pub fn winner(&self) -> Option<Side> {
        let State { winner, sides, tiles, .. } = &self.state;
        let living = living(&self.state);
        let plays = |side: &Side| living.contains(&called(*side));
        if winner.is_some() || sides.len() < 2 || living.contains(&PLAYER) || self.people.iter().any(plays) {
            return *winner;
        }
        let land = |side: &Side| tiles.iter().filter(|tile| tile.side == Some(*side)).count();
        living.into_iter().max_by_key(land)
    }

    pub(crate) fn was_late(&self) -> bool {
        self.late
    }

    pub fn lost(&self) -> &Lost {
        &self.lost
    }

    pub fn tally(&self) -> &Tally {
        &self.tally
    }

    /// As if the player had played so many turns: for scenes and tests.
    pub(crate) fn set_turns(&mut self, turns: u32) {
        self.tally.turns = turns;
    }

    /// Computed at the first question about a state, then kept until it changes.
    pub fn answers(&self) -> &Answers {
        self.answers.get_or_init(|| Answers::new(&self.state))
    }

    /// A command of the side whose turn it is. The end of the turn goes on where the player has met the goal.
    pub fn send(&mut self, command: Command) -> Result<Vec<Event>, Refusal> {
        let (mut next, mut events) = apply(&self.state, command)?;
        let own = self.state.side == PLAYER;
        let met = own && command == Command::End && next.winner == Some(PLAYER);
        if met {
            (next, events) = go_on(&self.state);
            self.passed.push(self.commands.len());
        }
        let whole = own && next.winner.is_none() && is_whole(&next);
        if whole {
            next.winner = Some(PLAYER);
            events.push(Event::Won { side: PLAYER });
        }
        self.take(command, next, &events);
        // The turn of the last tile counts too, though nobody ends it.
        if whole && command != Command::End {
            self.tally.turns += 1;
            self.reckon();
        }
        if met {
            self.tally.met.get_or_insert(self.tally.turns);
        }
        Ok(events)
    }

    /// Ends the turn and the match, if the goal is met. None: it is not.
    pub fn win(&mut self) -> Option<Vec<Event>> {
        let (next, events) = apply(&self.state, Command::End).ok()?;
        if self.state.side != PLAYER || next.winner != Some(PLAYER) {
            return None;
        }
        self.take(Command::End, next, &events);
        Some(events)
    }

    /// What a command has made takes the place of what was.
    fn take(&mut self, command: Command, next: State, events: &[Event]) {
        let side = self.state.side;
        let before = std::mem::replace(&mut self.state, next);
        let tally = self.tally;
        self.tally.add(command, events, &before);
        self.answers.take();
        self.commands.push(command);
        if side == PLAYER && command == Command::End {
            self.lost = Lost::default();
        }
        if side != PLAYER || command == Command::End {
            self.lost.add(events, &before);
        }
        if command == Command::End {
            self.late |= self.state.streak[PLAYER as usize + 1..].iter().any(|turns| *turns > 0);
            if side == PLAYER {
                self.reckon();
            }
            self.before = None;
            self.begin();
        } else if self.mind.is_none() {
            self.undo.push((before, tally));
        }
    }

    /// What the player's turn has brought, now that nothing of it can be taken back.
    fn reckon(&mut self) {
        let commands = self.commands[self.begun..].iter().copied();
        self.feats.add(self.undo.iter().map(|(before, _)| before).zip(commands));
        if self.state.learnt[PLAYER as usize].len() >= self.knew + 5 {
            self.feats.done.push("learn5");
        }
    }

    /// The rival whose turn it is chooses one more command, after those he has chosen. False: his turn has its end.
    pub fn think(&mut self) -> bool {
        let Some(mind) = self.mind.as_mut().filter(|_| self.state.winner.is_none()) else { return false };
        let last = self.ahead.back();
        if last.is_some_and(|last| last.command == Command::End || last.next.winner.is_some()) {
            return false;
        }
        let state = last.map_or(&self.state, |last| &last.next);
        let command = mind.choose(state);
        let (next, events) = apply(state, command).expect("a rival gives legal commands");
        self.ahead.push_back(Ahead { command, events, next });
        true
    }

    /// What the rival will do next, as far as he knows it.
    pub fn ahead(&self) -> &VecDeque<Ahead> {
        &self.ahead
    }

    /// The next command of the rival whose turn it is, already carried out. None: no rival's turn.
    pub fn rival(&mut self) -> Option<(Command, Vec<Event>)> {
        if self.ahead.is_empty() {
            self.think();
        }
        let Ahead { command, .. } = self.ahead.pop_front()?;
        let events = self.send(command).expect("a rival gives legal commands");
        Some((command, events))
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.before.is_some()
    }

    /// Takes the last command of this turn back, or a new start. False if there is none.
    pub fn undo(&mut self) -> bool {
        let Some((state, tally)) = self.undo.pop() else {
            let left = self.before.take();
            return left.map(|left| *self = *left).is_some();
        };
        (self.state, self.tally) = (state, tally);
        self.answers.take();
        self.commands.pop();
        true
    }

    /// Where the last command took the base of a rival.
    pub fn fell(&self) -> Option<TileId> {
        let Some(Command::Move { to, .. }) = self.commands.last() else { return None };
        self.undo.last().filter(|(before, _)| before.tiles[*to].cover == Cover::Base).map(|_| *to)
    }

    /// The commands to save. The open turn of a rival is left out: it comes again the same.
    pub(crate) fn kept(&self) -> &[Command] {
        let end = if self.mind.is_some() { self.begun } else { self.commands.len() };
        &self.commands[..end]
    }

    /// Whether this command ended a turn with the goal met, and went on.
    pub(crate) fn has_passed(&self, command: usize) -> bool {
        self.passed.contains(&command)
    }

    /// The side whose person plays next, until they do.
    pub(crate) fn waits(&self) -> Option<Side> {
        self.waits
    }

    /// That person has it: their side is the one that is played.
    pub(crate) fn sit(&mut self) {
        let Some(side) = self.waits.take() else { return };
        for holds in [HOLDS.replace(side), side] {
            self.swap(holds);
        }
        self.answers.take();
        (self.lost, self.before) = (Lost::default(), None);
    }

    fn swap(&mut self, holds: Side) {
        let swap = |side: &mut Side| *side = swapped(*side, holds);
        let State { tiles, side, sides, own_skills, learnt, taken, lost, earned, streak, winner, .. } =
            &mut self.state;
        for tile in tiles {
            tile.side.iter_mut().chain(tile.unit.as_mut().map(|unit| &mut unit.side)).for_each(swap);
        }
        sides.iter_mut().chain([side]).chain(winner).for_each(swap);
        let (own, other) = (PLAYER as usize, holds as usize);
        own_skills.swap(own, other);
        learnt.swap(own, other);
        taken.swap(own, other);
        lost.swap(own, other);
        earned.swap(own, other);
        streak.swap(own, other);
        self.terms.scenery.looks.swap(own, other);
    }

    /// A turn starts.
    fn begin(&mut self) {
        let turn = called(self.state.side);
        if self.state.winner.is_none() && turn != HOLDS.get() && self.people.contains(&turn) {
            self.waits = Some(turn);
        }
        self.begun = self.commands.len();
        self.undo.clear();
        let rival = self.rivals.iter().find(|r| r.side == self.state.side && self.state.winner.is_none());
        self.mind = rival.map(|&rival| Mind::new(&self.state, rival, self.level));
    }
}

impl Tally {
    fn add(&mut self, command: Command, events: &[Event], before: &State) {
        if before.side == PLAYER && command == Command::End {
            self.turns += 1;
            let own = before.stores.iter().filter(|(at, _)| before.tiles[**at].side == Some(PLAYER));
            self.ore = own.map(|(_, store)| store.ore).sum();
        }
        for event in events {
            match event {
                Event::BaseTaken { side: PLAYER, .. } => self.bases += 1,
                Event::Dark { unit, .. } if unit.side == PLAYER => self.dark += 1,
                Event::Made { what: Purchase::Unit, side, .. } => self.bought[*side as usize] += 1,
                _ => {}
            }
        }
    }
}

impl Lost {
    fn add(&mut self, events: &[Event], before: &State) {
        let taker = events.iter().find_map(|event| match event {
            Event::Moved { unit, .. } => Some(*unit),
            Event::Made { what: Purchase::Unit, side, .. } => {
                Some(Unit { side: *side, rank: Rank::One, born: before.turn, acted: true })
            }
            _ => None,
        });
        for event in events {
            match event {
                Event::Dark { at, unit } if unit.side == PLAYER => self.dark.push(*at),
                Event::Claimed { at, before: Some(PLAYER), .. } => {
                    self.taken.extend(taker.map(|taker| (*at, before.tiles[*at], taker)));
                }
                _ => {}
            }
            match *event {
                Event::Taken { at, unit, .. } | Event::Dark { at, unit } if unit.side == PLAYER => {
                    self.units.push(at);
                }
                Event::Claimed { at, before: Some(PLAYER), .. } => self.land.push(at),
                Event::Fell { ref tiles, ref units, side: PLAYER } => {
                    let units = units.iter().map(|(at, _)| *at);
                    self.units.extend(units.clone());
                    self.cut_off.extend(units);
                    self.land.extend(tiles);
                }
                Event::BaseMoved { from, to, side: PLAYER } => self.bases.push((from, to)),
                Event::BaseFounded { at, side: PLAYER } => self.cut = Some(at),
                Event::BaseFounded { at, .. } => self.founded = Some(at),
                Event::Spread { to, .. } if before.tiles[to].side == Some(PLAYER) => self.grown.push(to),
                _ => {}
            }
        }
    }
}

impl Answers {
    fn new(state: &State) -> Answers {
        let forecast = forecast(state);
        let dark = |event: &Event| if let Event::Dark { at, .. } = event { Some(*at) } else { None };
        let idle = |event: &Event| if let Event::Idle { at, .. } = event { Some(*at) } else { None };
        let things = things(state);
        let holding = |realm: Realm| {
            let price = |&what| Some((what, price(state, what, realm.tiles[0])?));
            Holding { prices: things.iter().filter_map(price).collect(), realm }
        };
        Answers {
            useful: useful(state),
            dark: forecast.events.iter().filter_map(dark).collect(),
            idle: forecast.events.iter().filter_map(idle).collect(),
            forecast,
            realms: realms(state).into_iter().filter(|r| r.side == state.side).map(holding).collect(),
            ways: (0..state.tiles.len()).map(|at| ways(state, at)).collect(),
        }
    }

    /// Where the unit on this tile can go, None without a unit.
    pub fn ways(&self, at: TileId) -> Option<&Ways> {
        self.ways.get(at)?.as_ref()
    }

    /// The realm of the side to move that holds this tile.
    pub fn holding(&self, at: TileId) -> Option<&Holding> {
        self.realms.iter().find(|h| h.realm.tiles.binary_search(&at).is_ok())
    }
}

fn ways(state: &State, from: TileId) -> Option<Ways> {
    let unit = state.tiles[from].unit?;
    let mut ways = Ways::default();
    if unit.acted && unit.side == state.side {
        return Some(ways);
    }
    for to in reach(state, from) {
        let tile = state.tiles[to];
        let foreign = tile.side.is_some_and(|side| side != unit.side);
        let built = !matches!(tile.cover, Cover::Empty | Cover::Spires);
        let list = match () {
            () if tile.unit.is_some() || (foreign && built) => &mut ways.fight,
            () if tile.side == Some(unit.side) => &mut ways.walk,
            () => &mut ways.claim,
        };
        list.push(to);
    }
    let closed = |&to: &TileId| {
        let need = needs(state, to, unit.side);
        need.is_none_or(|rank| rank > unit.rank).then_some((to, need))
    };
    // No lock stands over an own base or tower: no unit wants to get in there.
    let foreign = |to: &&TileId| state.tiles[**to].side != Some(unit.side);
    ways.closed = range(state, from, unit.side).iter().filter(foreign).filter_map(closed).collect();
    Some(ways)
}
