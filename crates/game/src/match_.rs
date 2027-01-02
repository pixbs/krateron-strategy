//! One match: whose turn, undo, rivals, what the screen asks at every moment. Draws nothing.

use std::cell::OnceCell;
use std::collections::{BTreeSet, VecDeque};

use planet::Home;
use planet::build::world::{Look, Looks, Race};
use rivals::Mind;
use rules::{
    Command, Cover, Event, Forecast, Free, Level, Purchase, Rank, Realm, Refusal, Rival, Side, Skill, State,
    Tile, TileId, Unit, Useful, apply, forecast, go_on, is_whole, learnable, living, needs, planets, price,
    range, reach, realms, useful,
};

use crate::achievements::Feats;
use crate::free::scenery;
use crate::place::Shared;
use crate::week;

/// Who holds the device. Where several people play that is another side each turn, and the match is seen with red in its
/// place: [`called`] knows its name.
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

/// Who plays a side of free play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Seat {
    Person,
    /// As sharp as this: 1 to 3.
    Rival(u32),
}

/// How a match begins, besides its level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Terms {
    /// Who plays each side, in turn order. Empty: as the level says.
    pub seats: Vec<Seat>,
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
    /// By side, of those that people play.
    lost: [Lost; 4],
    /// Several people play, and nobody has the device: each side stands in its own place.
    rests: bool,
    /// How many skills the player knew at the start.
    knew: usize,
    /// A rival has held enough land at the end of his turn.
    late: bool,
    pub(crate) feats: Feats,
    /// The match that was left for this one, until the first turn is over.
    before: Option<Box<Match>>,
    answers: OnceCell<Answers>,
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

/// What a person lost since the end of the last own turn, units that went dark at that end included.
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

/// The name of a side in this state, whoever holds the device: R-TURN-05.
pub(crate) fn called(state: &State, side: Side) -> Side {
    if state.people.len() < 2 {
        return side;
    }
    let mut names = Side::ALL.into_iter().filter(|name| state.sides.contains(name));
    let at = state.sides.iter().position(|one| *one == side);
    at.and_then(|at| names.nth(at)).unwrap_or(side)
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
    begin_with(shared, number, Terms { seats: Vec::new(), hard, easier, found, scenery })
}

/// The same, where it is known how it begins.
pub(crate) fn begin_with(shared: &mut Shared, number: u32, terms: Terms) -> bool {
    let Some(level) = find(&shared.levels, number) else { return false };
    let game = Match::with(level, terms);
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

    pub(crate) fn with(level: &Level, terms: Terms) -> Match {
        let Level { rivals, first, .. } = played(level, terms.hard);
        let (mut state, mut rivals) = (first.clone(), rivals.clone());
        if !terms.seats.is_empty() {
            let seats = || first.sides.iter().copied().zip(&terms.seats);
            let person = |(side, seat): (Side, &Seat)| (*seat == Seat::Person).then_some(side);
            state.people = seats().filter_map(person).collect();
            let rival = |(side, seat): (Side, &Seat)| match *seat {
                Seat::Person => None,
                Seat::Rival(sharp) => Some(rules::rival(side, sharp)),
            };
            rivals = seats().filter_map(rival).collect();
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
            rests: state.people.len() > 1 && state.winner.is_none(),
            state,
            commands: Vec::new(),
            passed: Vec::new(),
            begun: 0,
            tally: Tally::default(),
            undo: Vec::new(),
            mind: None,
            ahead: VecDeque::new(),
            lost: Default::default(),
            late: false,
            feats: Feats::default(),
            before: None,
            answers: OnceCell::new(),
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

    /// Who holds the device has the first look.
    pub(crate) fn scenery(&self) -> Scenery {
        let mut scenery = self.terms.scenery;
        scenery.looks.swap(PLAYER as usize, called(&self.state, PLAYER) as usize);
        scenery
    }

    /// The race of the first rival, or of the second person. Without one the planet is all basalt.
    pub(crate) fn opponent(&self) -> Race {
        let second = || self.state.people.get(1).map(|side| called(&self.state, *side));
        let side = self.rivals.first().map(|rival| rival.side).or_else(second);
        side.map_or(Race::Basalt, |side| self.terms.scenery.looks[side as usize].buildings)
    }

    /// Whether the person who has the device has not given a command yet.
    pub(crate) fn is_fresh(&self) -> bool {
        self.commands.is_empty()
            || self.is_shared() && self.state.turn == 0 && self.commands.len() == self.begun
    }

    /// Whether several people play it on this device.
    pub(crate) fn is_shared(&self) -> bool {
        self.state.people.len() > 1
    }

    /// The side whose person is to take the device. None: somebody has it.
    pub(crate) fn rests(&self) -> Option<Side> {
        self.rests.then(|| self.person())
    }

    /// The person whose turn it is, or comes next.
    fn person(&self) -> Side {
        let State { sides, side, people, .. } = &self.state;
        let living = living(&self.state);
        let at = sides.iter().position(|one| one == side).unwrap_or(0);
        let mut order = sides[at..].iter().chain(&sides[..at]);
        *order.find(|side| people.contains(side) && living.contains(side)).unwrap_or(&PLAYER)
    }

    /// Nobody has the device any more.
    pub(crate) fn rest(&mut self) {
        if self.is_shared() && !self.rests && self.winner().is_none() {
            self.swap(called(&self.state, PLAYER));
            self.rests = true;
        }
    }

    /// The person it waits for has it: the match is seen from that side.
    pub(crate) fn sit(&mut self) {
        if let Some(side) = self.rests() {
            self.swap(side);
            self.rests = false;
        }
    }

    /// This side and red change places.
    fn swap(&mut self, side: Side) {
        self.state.swap(PLAYER, side);
        self.lost.swap(PLAYER as usize, side as usize);
        for (_, tile, unit) in self.lost.iter_mut().flat_map(|lost| &mut lost.taken) {
            tile.swap(PLAYER, side);
            unit.side = unit.side.swapped(PLAYER, side);
        }
        self.tally.bought.swap(PLAYER as usize, side as usize);
        self.answers.take();
    }

    /// Who has won. Where no person has a base none of them gets a turn any more or ever comes back: that is a loss, and
    /// nobody has to watch the rivals until one of them is left.
    pub fn winner(&self) -> Option<Side> {
        let State { winner, sides, tiles, people, .. } = &self.state;
        let living = living(&self.state);
        if winner.is_some() || sides.len() < 2 || living.iter().any(|side| people.contains(side)) {
            return *winner;
        }
        let land = |side: &Side| tiles.iter().filter(|tile| tile.side == Some(*side)).count();
        living.into_iter().max_by_key(land)
    }

    pub(crate) fn was_late(&self) -> bool {
        self.late
    }

    pub fn lost(&self) -> &Lost {
        &self.lost[PLAYER as usize]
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
        if command == Command::End {
            self.lost[side as usize] = Lost::default();
        }
        for &own in &self.state.people {
            if side != own || command == Command::End {
                self.lost[own as usize].add(events, &before, own);
            }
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
        // Nobody knows whose deeds they are.
        if self.is_shared() {
            return;
        }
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
            let Some(left) = self.before.take() else { return false };
            *self = *left;
            self.rest();
            return true;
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

    /// A turn starts.
    fn begin(&mut self) {
        self.begun = self.commands.len();
        self.undo.clear();
        let side = self.state.side;
        let rival = self.rivals.iter().find(|rival| rival.side == side && self.state.winner.is_none());
        self.mind = rival.map(|&rival| Mind::new(&self.state, rival, self.level));
        if side != PLAYER && self.state.people.contains(&side) {
            self.rest();
        }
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
    /// `own`: whose losses they are.
    fn add(&mut self, events: &[Event], before: &State, own: Side) {
        let taker = events.iter().find_map(|event| match event {
            Event::Moved { unit, .. } => Some(*unit),
            Event::Made { what: Purchase::Unit, side, .. } => {
                Some(Unit { side: *side, rank: Rank::One, born: before.turn, acted: true })
            }
            _ => None,
        });
        for event in events {
            match event {
                Event::Dark { at, unit } if unit.side == own => self.dark.push(*at),
                Event::Claimed { at, before: Some(side), .. } if *side == own => {
                    self.taken.extend(taker.map(|taker| (*at, before.tiles[*at], taker)));
                }
                _ => {}
            }
            match *event {
                Event::Taken { at, unit, .. } | Event::Dark { at, unit } if unit.side == own => {
                    self.units.push(at);
                }
                Event::Claimed { at, before: Some(side), .. } if side == own => self.land.push(at),
                Event::Fell { ref tiles, ref units, side } if side == own => {
                    let units = units.iter().map(|(at, _)| *at);
                    self.units.extend(units.clone());
                    self.cut_off.extend(units);
                    self.land.extend(tiles);
                }
                Event::BaseMoved { from, to, side } if side == own => self.bases.push((from, to)),
                Event::BaseFounded { at, side } if side == own => self.cut = Some(at),
                Event::BaseFounded { at, .. } => self.founded = Some(at),
                Event::Spread { to, .. } if before.tiles[to].side == Some(own) => self.grown.push(to),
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

#[cfg(test)]
mod tests {
    use rules::Logic;

    use super::*;
    use crate::save::Save;

    /// Two people and a bot between them.
    fn three() -> Save {
        let level = Free { size: 4, rivals: 2, sharp: 1, planet: 7 }.level();
        let seats = vec![Seat::Person, Seat::Rival(2), Seat::Person];
        let game = Match::with(&level, Terms { seats, scenery: scenery(&level), ..Terms::default() });
        Save { playing: Some(game), ..Save::default() }
    }

    /// The state with each side in its own place.
    fn named(game: &Match) -> State {
        let mut state = game.state().clone();
        state.swap(PLAYER, called(&state, PLAYER));
        state
    }

    /// Both people play like a good bot. What they give, and how it ends.
    fn played() -> (Vec<Command>, Match) {
        let mut game = three().playing.unwrap();
        let mut given = Vec::new();
        while game.winner().is_none() {
            game.sit();
            if game.rival().is_some() {
                continue;
            }
            let own = game.state().side;
            assert_eq!(own, PLAYER, "who has the device is red to the screen");
            let mut mind = Mind::new(game.state(), Rival { side: own, hostility: 50, logic: Logic::Greedy }, 5);
            while game.winner().is_none() && game.rests().is_none() && game.state().side == PLAYER {
                let command = mind.choose(game.state());
                given.push(command);
                if command != Command::End || game.win().is_none() {
                    game.send(command).unwrap();
                }
            }
        }
        (given, game)
    }

    #[test]
    fn a_match_of_two_people_and_a_bot_goes_on_the_same_wherever_it_is_closed() {
        let (given, whole) = played();
        for often in [1, 7, 50] {
            let (mut save, mut given, mut done) = (three(), given.iter(), 0);
            while save.playing.as_ref().unwrap().winner().is_none() {
                done += 1;
                if done % often == 0 {
                    save = Save::read(&save.to_string(), &[]);
                    assert!(save.playing.as_ref().unwrap().rests().is_some(), "it opens at the hand-over");
                }
                let game = save.playing.as_mut().unwrap();
                game.sit();
                if game.rival().is_none() {
                    let command = *given.next().unwrap();
                    if command != Command::End || game.win().is_none() {
                        game.send(command).unwrap();
                    }
                }
            }
            let game = save.playing.unwrap();
            assert_eq!((named(&game), game.commands), (named(&whole), whole.commands.clone()));
        }
    }

    #[test]
    fn each_person_is_told_what_was_lost_since_their_own_turn() {
        let (given, _) = played();
        let (mut game, mut given) = (three().playing.unwrap(), given.into_iter());
        let (mut told, mut before) = ([0; 4], [None, None]);
        while game.winner().is_none() {
            if let Some(side) = game.rests() {
                let names = game.state().clone();
                game.sit();
                assert_eq!(called(game.state(), PLAYER), side);
                assert_eq!(named(&game), names, "each side is where it was");
                // What was theirs when they gave the device away and is not now.
                let own = |state: &State, at: usize| state.tiles[at].side == Some(side);
                if let Some(last) = before[usize::from(side != PLAYER)].as_ref() {
                    for at in (0..names.tiles.len()).filter(|at| own(last, *at) && !own(&names, *at)) {
                        assert!(game.lost().land.contains(&at), "{at} of {side:?}");
                        told[side as usize] += 1;
                    }
                }
            }
            if game.rival().is_none() {
                let holds = called(game.state(), PLAYER);
                let command = given.next().unwrap();
                if command == Command::End {
                    before[usize::from(holds != PLAYER)] = Some(named(&game));
                }
                if command != Command::End || game.win().is_none() {
                    game.send(command).unwrap();
                }
            }
        }
        assert!(told[Side::Red as usize] > 0 && told[Side::Green as usize] > 0, "{told:?}");
    }
}
