//! One match: whose turn, undo, rivals, what the screen asks at every moment. Draws nothing.

use std::cell::OnceCell;
use std::collections::VecDeque;

use rivals::Mind;
use rules::{
    Command, Cover, Event, Forecast, Level, Purchase, Rank, Realm, Refusal, Rival, Side, Skill, State,
    TileId, Useful, apply, forecast, living, needs, neighbours, price, reach, realms, useful,
};

use crate::place::Shared;

/// Who holds the device.
pub const PLAYER: Side = Side::Red;

pub struct Match {
    level: u32,
    hard: bool,
    easier: bool,
    rivals: Vec<Rival>,
    state: State,
    commands: Vec<Command>,
    /// How many commands were given before this turn.
    begun: usize,
    /// The state before each command of this turn. Empty while a rival thinks.
    undo: Vec<State>,
    /// The rival whose turn it is.
    mind: Option<Mind>,
    ahead: VecDeque<Ahead>,
    lost: Lost,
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

/// What the player lost since the end of the last own turn, units that went dark at that end included.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lost {
    pub units: Vec<TileId>,
    pub land: Vec<TileId>,
    /// From where to where.
    pub bases: Vec<(TileId, TileId)>,
    /// Own land that spires grew on.
    pub grown: Vec<TileId>,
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

/// The level with this number, `Level::id`.
pub fn find(levels: &[Level], number: u32) -> Option<&Level> {
    levels.iter().find(|level| level.id == number)
}

/// Begins a match: it stands in `Shared::save`, and its text is handed out. False if no level has this number.
/// `easier`: with 5 more ore.
pub(crate) fn begin(shared: &mut Shared, number: u32, hard: bool, easier: bool) -> bool {
    let Some(level) = find(&shared.levels, number) else { return false };
    let game = if easier { Match::easier(level) } else { Match::start(level) };
    shared.save.playing = Some(Match { hard, ..game });
    shared.output.save = Some(shared.save.to_string());
    true
}

/// Whether this level has the thing, at once or once it is learnt.
pub fn knows(state: &State, what: Purchase) -> bool {
    state.allow.contains(&what) || OPENS.iter().any(|(by, opens)| *opens == what && state.skills.contains(by))
}

/// What the side to move can buy at all: R-SKL-02.
fn things(state: &State) -> Vec<Purchase> {
    let listed = |what: &Purchase| OPENS.iter().any(|(by, opens)| opens == what && state.skills.contains(by));
    let mut things: Vec<Purchase> = state.allow.iter().copied().filter(|what| !listed(what)).collect();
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
    /// Tiles beside it that stay closed, and the rank they ask for.
    pub closed: Vec<(TileId, Rank)>,
}

impl Match {
    /// The same level begins the same match each time.
    pub fn start(level: &Level) -> Match {
        let mut new = Match {
            level: level.id,
            hard: false,
            easier: false,
            rivals: level.rivals.clone(),
            state: level.first.clone(),
            commands: Vec::new(),
            begun: 0,
            undo: Vec::new(),
            mind: None,
            ahead: VecDeque::new(),
            lost: Lost::default(),
            before: None,
            answers: OnceCell::new(),
        };
        new.begin();
        new
    }

    /// The level with 5 more ore for the player.
    pub fn easier(level: &Level) -> Match {
        let mut level = level.clone();
        let State { tiles, stores, .. } = &mut level.first;
        let own = stores.iter_mut().filter(|(at, _)| tiles[**at].side == Some(PLAYER));
        own.for_each(|(_, store)| store.ore += 5);
        Match { easier: true, ..Match::start(&level) }
    }

    /// From the start of its level. Undo in the first turn leads back to where it was left.
    pub fn again(&mut self, level: &Level) {
        if !self.commands.is_empty() {
            let start = if self.easier { Match::easier } else { Match::start };
            let new = Match { hard: self.hard, ..start(level) };
            let left = std::mem::replace(self, new);
            self.before = Some(Box::new(left));
        }
    }

    /// `Level::id`.
    pub fn level(&self) -> u32 {
        self.level
    }

    pub(crate) fn is_hard(&self) -> bool {
        self.hard
    }

    pub(crate) fn is_easier(&self) -> bool {
        self.easier
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// Who has won. A player without a base gets no turn any more and never comes back: that is a loss, and nobody has
    /// to watch the rivals until one of them is left.
    pub fn winner(&self) -> Option<Side> {
        let State { winner, sides, tiles, .. } = &self.state;
        let living = living(&self.state);
        if winner.is_some() || sides.len() < 2 || living.contains(&PLAYER) {
            return *winner;
        }
        let land = |side: &Side| tiles.iter().filter(|tile| tile.side == Some(*side)).count();
        living.into_iter().max_by_key(land)
    }

    pub fn lost(&self) -> &Lost {
        &self.lost
    }

    /// Computed at the first question about a state, then kept until it changes.
    pub fn answers(&self) -> &Answers {
        self.answers.get_or_init(|| Answers::new(&self.state))
    }

    /// A command of the side whose turn it is.
    pub fn send(&mut self, command: Command) -> Result<Vec<Event>, Refusal> {
        let (next, events) = apply(&self.state, command)?;
        let side = self.state.side;
        let before = std::mem::replace(&mut self.state, next);
        self.answers.take();
        self.commands.push(command);
        if side == PLAYER && command == Command::End {
            self.lost = Lost::default();
        }
        if side != PLAYER || command == Command::End {
            self.lost.add(&events, &before);
        }
        if command == Command::End {
            self.before = None;
            self.begin();
        } else if self.mind.is_none() {
            self.undo.push(before);
        }
        Ok(events)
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
        let Some(before) = self.undo.pop() else {
            let left = self.before.take();
            return left.map(|left| *self = *left).is_some();
        };
        self.state = before;
        self.answers.take();
        self.commands.pop();
        true
    }

    /// The commands to save. The open turn of a rival is left out: it comes again the same.
    pub(crate) fn kept(&self) -> &[Command] {
        let end = if self.mind.is_some() { self.begun } else { self.commands.len() };
        &self.commands[..end]
    }

    /// A turn starts.
    fn begin(&mut self) {
        self.begun = self.commands.len();
        self.undo.clear();
        let rival = self.rivals.iter().find(|r| r.side == self.state.side && self.state.winner.is_none());
        self.mind = rival.map(|&rival| Mind::new(&self.state, rival, self.level));
    }
}

impl Lost {
    fn add(&mut self, events: &[Event], before: &State) {
        for event in events {
            match *event {
                Event::Taken { at, unit, .. } | Event::Dark { at, unit } if unit.side == PLAYER => {
                    self.units.push(at);
                }
                Event::Claimed { at, before: Some(PLAYER), .. } => self.land.push(at),
                Event::Fell { ref tiles, side: PLAYER } => self.land.extend(tiles),
                Event::BaseMoved { from, to, side: PLAYER } => self.bases.push((from, to)),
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
    let closed = |&to: &TileId| Some((to, needs(state, to, unit.side).filter(|&rank| rank > unit.rank)?));
    ways.closed = neighbours(state.n, from).iter().filter_map(closed).collect();
    Some(ways)
}
