//! The words on the plate above the keys: what the chosen thing is, and why a tap did nothing.
//! Its words: `docs/interface.md`, "Words". It names nothing this planet does not have.

use std::cmp::Reverse;

use kit::Picture;
use kit::plate::Told;
use rules::{
    BARTER, Command, Cover, DRILL_EATS, Event, Figure, Goal, HIGH_EATS, Level, Purchase, Rank, Refusal, Seen,
    Side, Skill, State, Store, Tile, TileId, Unit, apply, campaign, drill_gives, guard, income, learnable,
    legal, needs, neighbours, range, tie, yields,
};

use super::hand::{Hand, pays};
use super::hud::{Chosen, Press};
use super::{figure, fog, lost, rival};
use crate::controls;
use crate::match_::{Lost, Match, PLAYER, called, knows, knows_energy};
use crate::place::Still;
use crate::scenes::Scene;
use crate::words::{self, Named, named, word};

/// Seconds the reason of a tap that did nothing stays.
const STAYS: f64 = 3.0;

/// A name, and what it is good for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Words {
    pub name: String,
    pub text: String,
    /// What a thing changes a turn: numbers with their signs.
    changes: Vec<(i32, &'static str)>,
}

impl Words {
    pub fn new(name: impl Into<String>, text: impl Into<String>) -> Self {
        Self { name: name.into(), text: text.into(), changes: Vec::new() }
    }

    /// The help of the guide, in its own words.
    pub fn help(text: &str) -> Self {
        Self::new(figure::name(Figure::GUIDE), text)
    }
}

/// So long the goal stands there at the start, if no tap comes: long enough to read it twice.
const GOAL: f64 = 5.0;

/// The answer to a tap. It goes with the next one.
struct Note {
    words: Words,
    /// Seconds until it goes by itself.
    left: Option<f64>,
}

#[derive(Default)]
pub(crate) struct Line {
    note: Option<Note>,
    shown: Option<Words>,
}

impl Line {
    pub fn step(&mut self, seconds: f64) {
        if let Some(Note { left: Some(left), .. }) = &mut self.note {
            *left -= seconds;
        }
        self.note.take_if(|note| note.left.is_some_and(|left| left <= 1e-6));
    }

    /// The last tap had this answer, or none.
    pub fn answer(&mut self, answer: Option<(Words, bool)>) {
        self.note = answer.map(|(words, stays)| Note { words, left: (!stays).then_some(STAYS) });
    }

    /// What wins, before anything else.
    pub fn goal(&mut self, words: Words) {
        self.note = Some(Note { words, left: Some(GOAL) });
    }

    pub fn note(&self) -> Option<Words> {
        self.note.as_ref().map(|note| note.words.clone())
    }

    /// What is wanted there now. True if it has to be drawn anew.
    pub fn show(&mut self, wanted: Option<Words>) -> bool {
        let new = self.shown != wanted;
        self.shown = wanted;
        new
    }

    pub fn shows(&self, words: &Words) -> bool {
        self.shown.as_ref() == Some(words)
    }

    /// `place`: where a plate with these words stands.
    pub fn draw(&self, picture: &mut Picture, place: impl FnOnce(&Told) -> [i32; 4]) {
        if let Some(Words { name, text, changes }) = &self.shown {
            let told = Told { name, words: text, changes };
            told.draw(picture, place(&told));
        }
    }

    /// Seconds until a note goes.
    pub fn next(&self) -> Option<f64> {
        self.note.as_ref()?.left
    }

    /// `Game::said`, behind what the match says.
    pub fn said(&self) -> Vec<String> {
        self.shown.iter().map(|Words { name, text, .. }| words::said([name, text])).collect()
    }
}

/// Whether this planet has the thing: to buy, or on a tile.
fn has(state: &State, what: Purchase, cover: Cover) -> bool {
    knows(state, what) || state.tiles.iter().any(|tile| tile.cover == cover)
}

fn learnt(state: &State, skill: Skill) -> bool {
    state.learnt[PLAYER as usize].contains(&skill)
}

fn has_ore(state: &State) -> bool {
    !state.allow.is_empty() || !learnable(state, PLAYER).is_empty()
}

/// Whether the player can have a unit of this rank here.
fn has_rank(state: &State, rank: Rank) -> bool {
    let own = |tile: &Tile| tile.unit.is_some_and(|unit| unit.side == PLAYER && unit.rank == rank);
    let bought = match rank {
        Rank::One => true,
        Rank::Two => knows(state, Purchase::Rank2),
        Rank::Three => knows(state, Purchase::Rank3),
    };
    bought || state.tiles.iter().any(own)
}

/// What a unit of this rank enters: R-UNIT-05 to R-UNIT-07.
fn takes(state: &State, rank: Rank) -> String {
    let mut parts = Vec::new();
    match rank {
        Rank::One => {
            parts.push(word!("takes.land"));
            if state.tiles.iter().any(|tile| tile.cover == Cover::Spires) {
                parts.push(word!("takes.spires"));
            }
            if has(state, Purchase::Panels, Cover::Panels) {
                parts.push(word!("takes.panels"));
            }
        }
        Rank::Two => {
            parts.push(word!("takes.rank-1"));
            if has(state, Purchase::Drill, Cover::Drill) {
                parts.push(word!("takes.drills"));
            }
            if learnt(state, Skill::Ram) && has(state, Purchase::Tower, Cover::Tower) {
                parts.push(word!("takes.towers"));
            }
            parts.push(word!("takes.bases"));
        }
        Rank::Three if has(state, Purchase::High, Cover::High) => parts.push(word!("takes.all-but-high")),
        Rank::Three => parts.push(word!("takes.all")),
    }
    words::list(&parts)
}

/// An own unit that can still act.
fn unit(state: &State, rank: Rank) -> String {
    let more = match rank {
        Rank::Two if learnt(state, Skill::Ram) => "",
        Rank::One | Rank::Two if has(state, Purchase::Tower, Cover::Tower) => word!("unit.tower-stops"),
        Rank::Three => word!("unit.eats"),
        _ => "",
    };
    words::sentences([&word!("unit.takes", what = takes(state, rank)), more])
}

fn water(state: &State) -> Words {
    let crossing = learnable(state, PLAYER).contains(&Skill::Crossing);
    let more = if crossing { word!("water.crossing") } else { "" };
    Words::new(word!("water.name"), words::sentences([word!("water.text"), more]))
}

/// Which rank of the player takes what lies there.
fn taken(state: &State, at: TileId, thing: Named) -> String {
    match needs(state, at, PLAYER) {
        None => word!("taken.never", thing = thing),
        Some(Rank::One) => word!("taken.any", thing = thing),
        Some(rank) if !has_rank(state, rank) => word!("taken.none-here", thing = thing, rank = rank as u8),
        Some(Rank::Three) => word!("taken.only", thing = thing, rank = 3),
        Some(rank) => word!("taken.rank", thing = thing, rank = rank as u8),
    }
}

/// `Blue`.
pub(crate) fn side(state: &State, side: Side) -> Named {
    colour(called(state, side))
}

/// The same by its colour.
pub(crate) fn colour(side: Side) -> Named {
    match side {
        Side::Red => named!("side.red"),
        Side::Yellow => named!("side.yellow"),
        Side::Green => named!("side.green"),
        Side::Blue => named!("side.blue"),
    }
}

/// The unit on this tile, else the tile.
fn about(state: &State, at: TileId) -> Words {
    let Some(here) = state.tiles[at].unit else { return ground(state, at) };
    let rank = here.rank as u8;
    let name = word!("name.rank", rank = rank);
    match here.side {
        PLAYER if here.acted => Words::new(name, word!("unit.done")),
        PLAYER if apply(state, Command::Rank(at)).is_ok() => {
            let takes = word!("unit.takes", what = takes(state, here.rank));
            Words::new(name, words::sentences([&takes, word!("unit.raising")]))
        }
        PLAYER => Words::new(name, unit(state, here.rank)),
        side => Words::new(
            word!("name.their-rank", side = self::side(state, side), rank = rank),
            taken(state, at, named!("thing.unit")),
        ),
    }
}

pub(crate) fn thing_of(cover: Cover) -> Named {
    match cover {
        Cover::Empty => named!("thing.land"),
        Cover::Spires => named!("thing.spires"),
        Cover::Base => named!("thing.base"),
        Cover::Panels => named!("thing.panels"),
        Cover::Drill => named!("thing.drill"),
        Cover::Tower => named!("thing.tower"),
        Cover::High => named!("thing.high-tower"),
    }
}

fn ground(state: &State, at: TileId) -> Words {
    match fog::has(state, at) {
        Seen::Now => bare(state, at),
        Seen::Before => {
            let Words { name, text, .. } = bare(state, at);
            Words::new(name, words::sentences([&text, word!("fog.before")]))
        }
        Seen::Never => Words::new(word!("fog.name"), word!("fog.text")),
    }
}

/// A tile as it is, or as it was seen last.
fn bare(state: &State, at: TileId) -> Words {
    let tile = state.tiles[at];
    if !tile.land {
        return water(state);
    }
    if tile.cover == Cover::Spires {
        return Words::new(word!("spires.name"), word!("spires.text"));
    }
    if tile.side == Some(PLAYER) {
        let words = own(state, tile.cover);
        // Under a unit it is not empty.
        let under = tile.unit.is_some() && tile.cover == Cover::Empty;
        return if under { Words::new(word!("lesson-name.land"), words.text) } else { words };
    }
    let thing = thing_of(tile.cover);
    let name = match tile.side {
        None => word!("name.free", thing = thing),
        Some(side) => word!("name.theirs", side = self::side(state, side), thing = thing),
    };
    Words::new(name, taken(state, at, thing))
}

/// A tile of the player and what stands on it.
fn own(state: &State, cover: Cover) -> Words {
    let energy = knows_energy(state);
    match cover {
        Cover::Empty | Cover::Spires => {
            let gives = if energy { word!("land.gives") } else { word!("land.walk") };
            let tower = if knows(state, Purchase::Tower) { word!("land.tower") } else { "" };
            Words::new(word!("land.name"), words::sentences([gives, tower]))
        }
        Cover::Base => {
            let gives = match (has_ore(state), energy) {
                (true, true) => word!("base.gives-both"),
                (true, false) => word!("base.gives-ore"),
                _ => word!("base.seat"),
            };
            let units = if knows(state, Purchase::Unit) { word!("base.units") } else { "" };
            Words::new(word!("name.base"), words::sentences([gives, units]))
        }
        Cover::Panels => {
            let energy = yields(state, PLAYER, Cover::Panels).energy;
            Words::new(word!("name.panels"), word!("panels.text", energy = energy))
        }
        Cover::Drill => {
            Words::new(word!("name.drill"), word!("drill.text", ore = drill_gives(state, PLAYER)))
        }
        Cover::Tower => Words::new(word!("name.tower"), word!("tower.text")),
        Cover::High => Words::new(word!("name.high-tower"), word!("high-tower.text", energy = HIGH_EATS)),
    }
}

/// A thing on a key.
fn thing(state: &State, what: Purchase) -> Words {
    let raised = |rank: u8, takes: String| {
        (word!("name.rank", rank = rank), words::sentences([&takes, word!("unit.raising")]))
    };
    let (name, text) = match what {
        Purchase::Unit => (word!("name.unit").to_owned(), unit(state, Rank::One)),
        Purchase::Rank2 => raised(2, word!("buy.rank-2", what = takes(state, Rank::Two))),
        Purchase::Rank3 => raised(3, word!("buy.rank-3", what = takes(state, Rank::Three))),
        Purchase::Panels => {
            let energy = yields(state, PLAYER, Cover::Panels).energy;
            (word!("name.panels").into(), word!("buy.panels", energy = energy))
        }
        Purchase::Drill => (word!("name.drill").into(), word!("buy.drill", ore = drill_gives(state, PLAYER))),
        Purchase::Tower => (word!("name.tower").into(), word!("buy.tower").into()),
        Purchase::High => (word!("name.high-tower").into(), word!("buy.high-tower").into()),
    };
    let Store { ore, energy } = change(state, what);
    let energy = if knows_energy(state) { energy } else { 0 };
    Words { changes: vec![(ore, "ore"), (energy, "energy")], ..Words::new(name, text) }
}

/// What a thing changes each turn while all of it runs.
fn change(state: &State, what: Purchase) -> Store {
    let mut change = Store::default();
    let mut eats = |now: Rank, before: Option<Rank>| {
        change -= now.upkeep();
        change += before.map(Rank::upkeep).unwrap_or_default();
    };
    match what {
        Purchase::Unit => eats(Rank::One, None),
        Purchase::Rank2 => eats(Rank::Two, Some(Rank::One)),
        Purchase::Rank3 => eats(Rank::Three, Some(Rank::Two)),
        Purchase::Panels => {
            change += yields(state, PLAYER, Cover::Panels);
            change -= income(Cover::Empty);
        }
        Purchase::Drill => {
            change = Store { ore: drill_gives(state, PLAYER), energy: -DRILL_EATS };
            change -= income(Cover::Empty);
        }
        Purchase::Tower => {
            change += income(Cover::Tower);
            change -= income(Cover::Empty);
        }
        Purchase::High => {
            change += income(Cover::High);
            change -= income(Cover::Tower);
        }
    }
    change
}

fn again(energy: i32) -> Words {
    Words::new(word!("again.name"), word!("again.text", energy = energy))
}

/// At the start of the player's turn: whose turns run, that the own land was cut, and what was lost.
pub(crate) fn news(game: &Match) -> Option<Words> {
    let state = game.state();
    // The ring has just said it, but where several people play nobody speaks: units that fell come before it.
    let told = !game.is_shared() && !game.lost().units.is_empty();
    let warns = rival::counts(state).filter(|_| !told).map(|(side, left)| {
        let name = word!("wins.name", side = self::side(state, side), turns = left);
        Words::new(name, word!("wins.text"))
    });
    // Units that fell with their land are told first.
    let cut = || game.lost().cut_off.is_empty().then_some(game.lost().cut?);
    let cut = || cut().map(|_| Words::new(word!("cut.name"), word!("cut.text")));
    stuck(state).or(warns).or_else(cut).or_else(|| lost(game)).or_else(|| holds(game))
}

/// At the start of a turn where several people play: whose it is, and what there is to know.
pub(crate) fn turn(game: &Match) -> Words {
    let text = match news(game) {
        // That something was lost is plain from what it is.
        Some(news) if lost(game).is_some_and(|lost| lost == news) => news.text,
        Some(news) => words::said(&[news.name, news.text]),
        None if game.state().turn == 0 => goal(game).text,
        None => String::new(),
    };
    Words::new(word!("turn.name", side = side(game.state(), PLAYER)), text)
}

/// Nobody gets any farther, and this is the last turn: R-VIC-07, R-VIC-08. One step back opens the way for a rival, mostly.
fn stuck(state: &State) -> Option<Words> {
    tie(state).filter(|_| state.shut)?;
    let opens = |command| apply(state, command).is_ok_and(|(next, _)| tie(&next).is_none());
    let mut moves = legal(state).into_iter().filter(|command| matches!(command, Command::Move { .. }));
    let open = if moves.any(opens) { word!("stuck.open") } else { "" };
    Some(Words::new(word!("stuck.name"), words::sentences([word!("stuck.text"), open])))
}

/// The goal is met.
pub(crate) fn offer() -> Words {
    Words::new(word!("can-win.name"), word!("can-win.text"))
}

/// So many turns the player's land has still to be held, if it is enough.
pub(crate) fn left(game: &Match) -> Option<u32> {
    let Goal::Land { turns, .. } = game.state().goal else { return None };
    let held = game.answers().forecast.state.streak[PLAYER as usize];
    turns.checked_sub(held).filter(|left| held > 0 && *left > 0)
}

/// So many rounds are still to come where the player has to hold out.
pub(crate) fn rounds(game: &Match) -> Option<u32> {
    let Goal::Hold(rounds) = game.state().goal else { return None };
    Some(rounds.saturating_sub(game.state().turn))
}

/// The player has enough land, and it has to be held.
fn holds(game: &Match) -> Option<Words> {
    left(game).map(|turns| Words::new(word!("hold.name"), word!("hold.text", turns = turns)))
}

/// What was bought costs more the next time.
pub(crate) fn climbs(game: &Match, command: Command) -> Option<Words> {
    let (what, at, thing) = match command {
        Command::Unit(at) | Command::Beyond { at, .. } => (Purchase::Unit, at, named!("thing.unit")),
        Command::Panels(at) => (Purchase::Panels, at, named!("thing.panels")),
        Command::Drill(at) => (Purchase::Drill, at, named!("thing.drill")),
        _ => return None,
    };
    let price = rules::price(game.state(), what, at)?;
    Some(Words::new(word!("climbs.name"), word!("climbs.text", thing = thing, price = price)))
}

/// What the player's own command brought that needs a word: a base that founds itself, enough land, a raised unit.
pub(crate) fn brought(game: &Match, command: Command, events: &[Event]) -> Option<Words> {
    let shows = |event: &Event| matches!(event, Event::BaseMoved { .. } | Event::Fell { .. });
    let hides = game.state().fog.is_some() && !events.iter().any(shows);
    let base = events.iter().find_map(|event| match *event {
        Event::BaseMoved { side, .. } if side != PLAYER => {
            // A quarter of little is nothing.
            let ore = events.iter().find_map(|event| match event {
                Event::BaseTaken { ore, .. } => Some(*ore),
                _ => None,
            });
            let text = word!("rival.lost-base-text", ore = ore.unwrap_or_default());
            Some(Words::new(word!("rival.lost-base", side = self::side(game.state(), side)), text))
        }
        // Where their new one stands is not seen, or there is none.
        Event::BaseTaken { side, .. } if side != PLAYER && hides => {
            let name = word!("rival.lost-base", side = self::side(game.state(), side));
            Some(Words::new(name, word!("rival.lost-base-fog")))
        }
        Event::BaseFounded { side, .. } if side != PLAYER => Some(Words::new(
            word!("rival.cut", side = self::side(game.state(), side)),
            if knows_energy(game.state()) { word!("rival.cut-energy") } else { word!("rival.cut-ore") },
        )),
        Event::Fell { ref units, side, .. } if side != PLAYER && !units.is_empty() => {
            let name = word!("rival.lost-units", side = self::side(game.state(), side), units = units.len());
            Some(Words::new(name, word!("rival.lost-units-text")))
        }
        _ => None,
    });
    let raised = || {
        let Command::Rank(at) = command else { return None };
        let rank = game.state().tiles[at].unit?.rank as u8;
        Some(Words::new(word!("name.rank", rank = rank), word!("unit.raised")))
    };
    base.or_else(|| joins(game, events)).or_else(|| holds(game)).or_else(raised)
}

/// Own land came together: a base gave way, or a drill that had no base has one. Ore and energy change with it.
fn joins(game: &Match, events: &[Event]) -> Option<Words> {
    if events.iter().any(|event| matches!(event, Event::Joined { side: PLAYER, .. })) {
        return Some(Words::new(word!("joins.name"), word!("joins.text")));
    }
    let (state, answers) = (game.state(), game.answers());
    let taken = |event: &Event| match event {
        Event::Claimed { at, side: PLAYER, .. } => Some(*at),
        _ => None,
    };
    let at = events.iter().find_map(taken)?;
    let realm = &answers.holding(at)?.realm;
    // All that hangs together with the base without this tile was there before.
    let mut met = vec![realm.base?];
    let mut next = 0;
    while next < met.len() {
        let near = neighbours(state.n, met[next]).iter().copied();
        let fresh: Vec<TileId> =
            near.filter(|id| *id != at && realm.tiles.contains(id) && !met.contains(id)).collect();
        met.extend(fresh);
        next += 1;
    }
    let works = |id: &&TileId| state.tiles[**id].cover == Cover::Drill && !answers.idle.contains(id);
    realm.tiles.iter().filter(works).find(|id| **id != at && !met.contains(id))?;
    let text = word!("wakes.text", ore = drill_gives(state, PLAYER), energy = DRILL_EATS);
    Some(Words::new(word!("wakes.name"), text))
}

/// All that rivals took since the last own turn, and units that had no energy. Until the first own action.
pub(crate) fn lost(game: &Match) -> Option<Words> {
    told(game.state(), lost::open(game)?)
}

fn told(state: &State, lost: &Lost) -> Option<Words> {
    let (units, tiles, bases) = (lost.units.len(), lost.land.len(), lost.bases.len());
    let (count, dark, cut_off) = (units + tiles + bases, lost.dark.len(), lost.cut_off.len());
    let gone = [
        (units, word!("lost.units", units = units)),
        (tiles, word!("lost.tiles", tiles = tiles)),
        (bases, word!("lost.bases", bases = bases)),
    ];
    let gone: Vec<_> = gone.into_iter().filter(|(count, _)| *count > 0).map(|(_, words)| words).collect();
    // By name: blue, green, yellow.
    let mut takers: Vec<_> = lost.taken.iter().map(|(.., unit)| (unit.side, unit.rank)).collect();
    takers.sort_by_key(|(side, rank)| (Reverse(called(state, *side) as usize), *rank));
    takers.dedup();
    let takers: Vec<_> =
        takers.into_iter().map(|(side, rank)| (self::side(state, side), rank as u8)).collect();
    // All units that were not dark fell with their land, and nobody walked onto more of it than the cut took.
    let all_cut = cut_off > 0 && cut_off + dark == units && lost.taken.len() == takers.len();
    let took = match (&takers[..], all_cut) {
        ([], _) => String::new(),
        (&[(side, rank)], false) => word!("lost.took", side = side, rank = rank, count = count - dark),
        (&[(side, rank)], true) => word!("lost.cut", side = side, rank = rank),
        (&[(side, rank), (other, other_rank)], false) => {
            word!("lost.took-two", side = side, rank = rank, other = other, other_rank = other_rank)
        }
        (&[(side, rank), (other, other_rank)], true) => {
            word!("lost.cut-two", side = side, rank = rank, other = other, other_rank = other_rank)
        }
        (_, false) => word!("lost.took-many", units = lost.taken.len()),
        (_, true) => word!("lost.cut-many", units = lost.taken.len()),
    };
    let fell = !takers.is_empty() && cut_off > 0 && !all_cut;
    let fell = if fell { word!("lost.cut-some", units = cut_off) } else { String::new() };
    let starved = match dark {
        0 => String::new(),
        _ if dark == count && lost.no_ore => word!("lost.no-ore", count = count),
        _ if dark == count => word!("lost.dark", count = count),
        _ if lost.no_ore => word!("lost.no-ore-some", units = dark),
        _ => word!("lost.dark-some", units = dark),
    };
    let gone = word!("lost.all", list = words::list(&gone));
    (count > 0).then(|| Words::new(word!("lost.name"), words::sentences([&gone, &took, &fell, &starved])))
}

/// What stood on a tile and who took it. `there`: he still stands there and has his name on the plate.
fn took(state: &State, stood: &Tile, unit: &Unit, there: bool) -> String {
    let lost = stood.unit.map(|unit| unit.rank as u8);
    let (side, rank) = (side(state, unit.side), unit.rank as u8);
    // Spires were no loss, the land under them was.
    let thing = if stood.cover == Cover::Spires { named!("thing.land") } else { thing_of(stood.cover) };
    let alone = stood.cover == Cover::Empty;
    match (lost, there) {
        (None, true) => word!("since.it-took", thing = thing),
        (None, false) => word!("since.took", side = side, rank = rank, thing = thing),
        (Some(lost), true) if alone => word!("since.it-took-unit", lost = lost),
        (Some(lost), false) if alone => word!("since.took-unit", side = side, rank = rank, lost = lost),
        (Some(lost), true) => word!("since.it-took-both", lost = lost, thing = thing),
        (Some(lost), false) => {
            word!("since.took-both", side = side, rank = rank, lost = lost, thing = thing)
        }
    }
}

/// These words about a tile, after what the player lost there.
fn since(game: &Match, at: TileId, words: Words) -> Words {
    let state = game.state();
    let there = |units: Vec<(TileId, Side, Rank)>| units.into_iter().find(|(tile, ..)| *tile == at);
    let words = match (there(fog::coming(state)), there(fog::sleepers(state))) {
        (Some((_, side, rank)), _) => wave(state, side, rank),
        (_, Some((_, side, rank))) => asleep(state, side, rank),
        _ => words,
    };
    let Some(lost) = lost::open(game) else { return words };
    let text = if let Some((_, stood, unit)) = lost.taken.iter().find(|(tile, ..)| *tile == at) {
        took(state, stood, unit, state.tiles[at].unit.is_some_and(|now| now.side == unit.side))
    } else if lost.bases.iter().any(|(_, to)| *to == at) {
        word!("since.base").into()
    } else if lost.dark.contains(&at) {
        let words: &str = if lost.no_ore { word!("since.no-ore") } else { word!("since.dark") };
        words.into()
    } else if lost.cut_off.contains(&at) {
        word!("since.cut-off").into()
    } else if lost.land.contains(&at) {
        word!("since.land").into()
    } else {
        return words;
    };
    // On own land the keys say the rest.
    let more = if state.tiles[at].side == Some(PLAYER) { "" } else { &words.text };
    Words::new(words.name, words::sentences([&text, more]))
}

/// A unit of a wave comes here when the next round begins.
fn wave(state: &State, side: Side, rank: Rank) -> Words {
    let name = word!("name.their-rank", side = self::side(state, side), rank = rank as u8);
    Words::new(name, word!("wave.text"))
}

/// A unit sleeps here until something wakes it.
fn asleep(state: &State, side: Side, rank: Rank) -> Words {
    Words::new(wave(state, side, rank).name, word!("asleep.text"))
}

fn starves(units: usize, no_ore: bool) -> Words {
    let name = if no_ore { word!("starves.ore") } else { word!("starves.name") };
    Words::new(name, word!("starves.text", units = units))
}

/// What the player has in hand.
pub(crate) fn chosen(game: &Match, chosen: Chosen) -> Words {
    match chosen {
        Chosen::Unit(at) => since(game, at, foe(game, None, at).unwrap_or_else(|| about(game.state(), at))),
        Chosen::Tile(at) if game.state().tiles[at].cover == Cover::Base && pays(game, at) => {
            let lands = learnt(game.state(), Skill::Landing);
            let text = if lands { word!("base.lands") } else { word!("base.new-unit") };
            since(game, at, Words::new(word!("name.base"), text))
        }
        Chosen::Tile(at) => since(game, at, ground(game.state(), at)),
    }
}

/// Nothing is chosen, and units will starve.
pub(crate) fn dark(game: &Match) -> Option<Words> {
    let count = game.answers().dark.len();
    (count > 0 && knows_energy(game.state())).then(|| starves(count, lacks_ore(game)))
}

/// Units will starve, and energy is not what they lack.
pub(crate) fn lacks_ore(game: &Match) -> bool {
    let dark = &game.answers().dark;
    !dark.is_empty() && dark.iter().all(|at| rules::lacks_ore(game.state(), *at))
}

/// While a rival moves.
pub(crate) fn theirs() -> &'static str {
    word!("turn.theirs")
}

/// The turn of a rival.
pub(crate) fn his(state: &State) -> Words {
    Words::new(side(state, state.side).text, theirs())
}

/// The key under the finger or the pointer, or the one that still looks for its tile.
pub(crate) fn pressed(game: &Match, hand: &Hand, press: Option<Press>) -> Option<Words> {
    let words = match (press, hand.buying) {
        (Some(Press::Buy(what)), _) => thing(game.state(), what),
        (Some(Press::Again(at)), _) => {
            let (next, _) = apply(game.state(), Command::Again(at)).ok()?;
            again(energy(game.state()) - energy(&next))
        }
        (Some(Press::Barter(_)), _) => {
            Words::new(word!("barter.name"), word!("barter.text", energy = BARTER))
        }
        (_, Some(what)) => thing(game.state(), what),
        _ => return None,
    };
    let [dark, _] = hand.starved(game, press);
    if dark.len() <= game.answers().dark.len() {
        return Some(words);
    }
    let next = hand.done(game, press)?;
    Some(starves(dark.len(), dark.iter().all(|at| rules::lacks_ore(&next, *at))))
}

/// Of all realms together.
fn energy(state: &State) -> i32 {
    state.stores.values().map(|store| store.energy).sum()
}

/// Why this key did nothing.
pub(crate) fn refused(game: &Match, hand: &Hand, press: Press) -> Option<Words> {
    let state = game.state();
    let lacks = |command| match apply(state, command) {
        Err(Refusal::LacksEnergy { price, energy }) => {
            Some(Words::new(word!("dear.name"), word!("dear.energy", price = price, energy = energy)))
        }
        _ => None,
    };
    match press {
        Press::Again(at) => lacks(Command::Again(at)),
        Press::Barter(at) => lacks(Command::Barter(at)),
        Press::Buy(what) => {
            let (Chosen::Unit(at) | Chosen::Tile(at)) = hand.chosen?;
            let holding = game.answers().holding(at)?;
            let price = holding.prices.iter().find(|(known, _)| *known == what)?.1;
            let ore = state.stores.get(&holding.realm.base?)?.ore;
            Some(Words::new(word!("dear.name"), word!("dear.ore", price = price, ore = ore)))
        }
        _ => None,
    }
}

fn far() -> Words {
    Words::new(word!("far.name"), word!("far.text"))
}

/// Which tower beside this tile keeps a unit of this rank out: R-GRD-01.
fn guarded(state: &State, at: TileId, rank: Rank) -> Option<Words> {
    let side = state.tiles[at].side.filter(|side| *side != PLAYER)?;
    let guards = neighbours(state.n, at).iter().filter_map(|&near| Some((guard(state, near, side)?, near)));
    let (_, near) = guards.max_by_key(|(strong, _)| *strong).filter(|(strong, _)| *strong >= rank)?;
    let high = state.tiles[near].cover == Cover::High;
    let by = if high { word!("guarded.high-tower") } else { word!("guarded.tower") };
    let need = match needs(state, at, PLAYER) {
        None => word!("guarded.never").into(),
        Some(rank) => word!("guarded.needs", rank = rank as u8),
    };
    Some(Words::new(word!("guarded.name"), words::sentences([by, &need])))
}

/// A rival's unit that a rank of the player takes, but not now. `from`: the own unit that was to go there, else all.
fn foe(game: &Match, from: Option<TileId>, at: TileId) -> Option<Words> {
    let state = game.state();
    state.tiles[at].unit.filter(|unit| unit.side != PLAYER)?;
    let need = needs(state, at, PLAYER)?;
    let strong = |id: &TileId| {
        state.tiles[*id].unit.filter(|unit| unit.side == PLAYER && unit.rank >= need).map(|unit| (*id, unit))
    };
    let units: Vec<(TileId, Unit)> = match from.as_ref().and_then(strong) {
        Some(unit) => vec![unit],
        None => (0..state.tiles.len()).filter_map(|id| strong(&id)).collect(),
    };
    let reaches = |id: TileId| game.answers().ways(id).is_some_and(|ways| ways.fight.contains(&at));
    if units.is_empty() || units.iter().any(|(id, unit)| !unit.acted && reaches(*id)) {
        return None;
    }
    let why = if units.iter().all(|(_, unit)| unit.acted) {
        word!("yours.done", units = units.len())
    } else {
        word!("yours.far", units = units.len())
    };
    let Words { name, text, .. } = about(state, at);
    Some(Words::new(name, words::sentences([&text, &why])))
}

/// What a tap on this tile is told, and whether that stays until the next tap. `from`: the own unit that was
/// to go there. `holds`: the tap has chosen something, and that speaks for itself.
pub(crate) fn tapped(game: &Match, from: Option<TileId>, at: TileId, holds: bool) -> Option<(Words, bool)> {
    let state = game.state();
    // Be it far or near: nobody goes there.
    if fog::has(state, at) != Seen::Now {
        return Some((since(game, at, ground(state, at)), false));
    }
    if let Some((from, unit)) = from.and_then(|from| Some((from, state.tiles[from].unit?)))
        && state.tiles[at].land
    {
        if unit.acted {
            let done = (!holds && state.tiles[at].side != Some(PLAYER)).then(|| (about(state, from), false));
            return done.or_else(|| Some((since(game, at, foe(game, Some(from), at)?), true)));
        }
        let near = range(state, from, unit.side).contains(&at);
        if near && let Some(words) = guarded(state, at, unit.rank) {
            return Some((words, false));
        }
        if !near && !holds {
            return Some((far(), false));
        }
        if let Some(words) = foe(game, Some(from), at) {
            return Some((since(game, at, words), true));
        }
    }
    (!holds).then(|| (since(game, at, about(state, at)), state.tiles[at].side.is_some()))
}

/// A thing in hand does not fit there.
pub(crate) fn missed() -> Words {
    Words::new(word!("missed.name"), word!("missed.text"))
}

/// What wins, in real numbers, and how much of it the player has.
pub(crate) fn wins(game: &Match) -> [String; 2] {
    let state = game.state();
    let comes = || Hand::default().view(game).comes();
    match state.goal {
        Goal::Land { percent, turns } => {
            let count = |fits: &dyn Fn(&Tile) -> bool| state.tiles.iter().filter(|tile| fits(tile)).count();
            let (land, own) = (count(&|tile| tile.land), count(&|tile| tile.side == Some(PLAYER)));
            let wanted = (percent as usize * land).div_ceil(100);
            [
                word!("goal.hold", wanted = wanted, land = land, turns = turns),
                word!("goal.you-hold", own = own),
            ]
        }
        Goal::Ore(wanted) => {
            [word!("goal.ore", wanted = wanted), word!("goal.you-make-ore", ore = comes().ore)]
        }
        Goal::Energy(wanted) => {
            [word!("goal.energy", wanted = wanted), word!("goal.you-make-energy", energy = comes().energy)]
        }
        Goal::Hold(turns) => {
            let left = turns.saturating_sub(state.turn);
            [word!("goal.hold-out", turns = turns), word!("goal.turns-left", left = left)]
        }
    }
}

/// The same on a plate. The last tiles of the rivals are counted.
pub(crate) fn goal(game: &Match) -> Words {
    let state = game.state();
    let left = state.tiles.iter().filter(|tile| tile.side.is_some_and(|side| side != PLAYER)).count();
    let text = match state.goal {
        Goal::Land { percent: 100, .. } if left > 0 => {
            let take = match state.sides[..] {
                [_, rival] => word!("goal.take-all", side = controls::whose(state, rival)),
                _ => word!("goal.take-all-others").into(),
            };
            // In fog nobody knows how many.
            let left = if state.fog.is_some() { String::new() } else { word!("goal.left", tiles = left) };
            words::sentences([&take, &left])
        }
        _ => {
            let [wanted, now] = wins(game);
            words::sentences([&wanted, &now])
        }
    };
    Words::new(word!("goal.name"), text)
}

/// Everything the line can say on a planet that has all there is, one time each.
fn all() -> Vec<Words> {
    const HERE: TileId = 41;
    let mut state = super::hand::land("red 6 38-42 63\nred rank1 38\nstore 40 3 7");
    let things = [
        Purchase::Unit,
        Purchase::Rank2,
        Purchase::Rank3,
        Purchase::Panels,
        Purchase::Drill,
        Purchase::Tower,
        Purchase::High,
    ];
    state.allow = things.to_vec();
    state.skills = vec![Skill::Crossing];
    let mut all = Vec::new();
    for side in [Some(PLAYER), Some(Side::Yellow), None] {
        state.tiles[HERE] = Tile { side, ..state.tiles[HERE] };
        for (rank, acted) in
            [(Rank::One, false), (Rank::Two, false), (Rank::Three, false), (Rank::Three, true)]
        {
            state.tiles[HERE].unit = side.map(|side| Unit { side, rank, born: 0, acted, ember: false });
            all.push(about(&state, HERE));
        }
        state.tiles[HERE].unit = None;
        for cover in
            [Cover::Empty, Cover::Base, Cover::Panels, Cover::Drill, Cover::Tower, Cover::High, Cover::Spires]
        {
            // Nobody has no base.
            if side.is_some() || cover != Cover::Base {
                state.tiles[HERE].cover = cover;
                all.push(ground(&state, HERE));
            }
        }
        state.tiles[HERE].cover = Cover::Empty;
    }
    all.extend(things.map(|what| thing(&state, what)));
    all.extend([again(3), starves(1, false), starves(12, false), starves(12, true)]);
    all.push(Words::new(word!("dear.name"), word!("dear.ore", price = 14, ore = 12)));
    all.push(Words::new(word!("dear.name"), word!("dear.energy", price = 3, energy = 1)));
    let yellow = side(&state, Side::Yellow);
    all.push(Words::new(word!("wins.name", side = yellow, turns = 1), word!("wins.text")));
    all.push(Words::new(word!("rival.cut", side = yellow), word!("rival.cut-energy")));
    all.push(Words::new(word!("rival.lost-base", side = yellow), word!("rival.lost-base-text", ore = 1)));
    let fell = word!("rival.lost-units", side = yellow, units = 12);
    all.push(Words::new(fell, word!("rival.lost-units-text")));
    all.push(Words::new(word!("cut.name"), word!("cut.text")));
    let text = words::sentences([word!("stuck.text"), word!("stuck.open")]);
    all.push(Words::new(word!("stuck.name"), text));
    all.push(offer());
    let by = |side, rank| Unit { side, rank, born: 0, acted: true, ember: false };
    let (yellow, green) = (by(Side::Yellow, Rank::Two), by(Side::Green, Rank::Three));
    let stood = Tile { unit: Some(by(PLAYER, Rank::One)), cover: Cover::High, ..state.tiles[HERE] };
    let losses = [
        (vec![yellow], 0, 0),
        (vec![yellow], 12, 0),
        (vec![yellow], 1, 0),
        (vec![], 0, 1),
        (vec![], 0, 12),
        (vec![yellow, green], 0, 12),
        (vec![yellow, green], 12, 0),
    ];
    for (takers, cut_off, dark) in losses {
        let (units, land) = (vec![HERE; takers.len() + cut_off + dark], vec![HERE; 12 * takers.len()]);
        let bases = vec![(HERE, HERE); takers.len()];
        let taken = takers.into_iter().map(|taker| (HERE, stood, taker)).collect();
        let (cut_off, dark) = (vec![HERE; cut_off], vec![HERE; dark]);
        all.extend(told(&state, &Lost { units, land, bases, taken, cut_off, dark, ..Lost::default() }));
    }
    let takes = |thing: Named| word!("taken.rank", thing = thing, rank = 3);
    let since = |there, thing| words::sentences([&took(&state, &stood, &yellow, there), &takes(thing)]);
    let name = word!("name.their-rank", side = side(&state, Side::Yellow), rank = 3);
    all.push(Words::new(name, since(true, named!("thing.unit"))));
    let name = word!("name.theirs", side = side(&state, Side::Yellow), thing = named!("thing.high-tower"));
    all.push(Words::new(name, since(false, named!("thing.high-tower"))));
    // Yellow has tile 41, and a tower that guards it on 42.
    for at in [HERE, 42] {
        state.tiles[at] = Tile { side: Some(Side::Yellow), ..state.tiles[at] };
    }
    for cover in [Cover::Tower, Cover::High] {
        state.tiles[42].cover = cover;
        all.extend(guarded(&state, HERE, Rank::One));
    }
    all.extend([far(), water(&state)]);
    let goals = [
        Goal::Land { percent: 60, turns: 3 },
        Goal::Land { percent: 100, turns: 1 },
        Goal::Ore(12),
        Goal::Energy(12),
        Goal::Hold(12),
    ];
    all.push(wave(&state, Side::Yellow, Rank::Two));
    all.push(asleep(&state, Side::Yellow, Rank::Two));
    all.extend(goals.map(|goal| {
        let first = State { goal, ..state.clone() };
        self::goal(&Match::start(&Level { first, ..campaign().swap_remove(10) }))
    }));
    let mut once = Vec::new();
    all.into_iter().for_each(|words| {
        if !once.contains(&words) {
            once.push(words);
        }
    });
    once
}

/// As many plates as there is room for, from the one after those of the pages before.
fn page(picture: &mut Picture, page: usize) {
    let (width, height) = (picture.width as i32, picture.height as i32);
    let wide = if height > width { width - 28 } else { 128 };
    let [mut x, mut y, mut at] = [4, 4, 0];
    for words in all() {
        let told = Told { name: &words.name, words: &words.text, changes: &words.changes };
        let [broad, high] = told.size(wide);
        if y + high > height {
            (x, y) = (x + wide + 4, 4);
        }
        if x + wide > width {
            (x, y, at) = (4, 4, at + 1);
        }
        if at == page as i32 {
            told.draw(picture, [x, y, broad, high]);
        }
        y += high + 4;
    }
}

pub(crate) const SCENES: &[Scene] = &[
    ("line", || Box::new(Still(|picture| page(picture, 0)))),
    ("line-2", || Box::new(Still(|picture| page(picture, 1)))),
    ("line-3", || Box::new(Still(|picture| page(picture, 2)))),
    ("line-4", || Box::new(Still(|picture| page(picture, 3)))),
    ("line-5", || Box::new(Still(|picture| page(picture, 4)))),
];

#[cfg(test)]
mod tests {
    use rules::{legal, reach};

    use super::*;
    use crate::Input;
    use crate::place::Shared;
    use crate::play::Play;
    use crate::{Game, Screen};

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    /// Red with a rank 1 on tile 38 and a rank 2 on 63 against blue, whose base on 35 has the tower on 36 beside it.
    fn table() -> Match {
        let mut first =
            super::super::hand::land("red 6 38-42 63\nred rank1 38 39!\nred rank2 63\nstore 40 1 7");
        first.tiles[36].cover = Cover::Tower;
        Match::start(&Level { first, ..campaign().swap_remove(10) })
    }

    #[test]
    fn ore_of_a_base_is_named_only_if_there_was_some() {
        let told = |ore| {
            let events = [
                Event::BaseTaken { at: 35, side: Side::Blue, by: PLAYER, ore },
                Event::BaseMoved { from: 35, to: 36, side: Side::Blue },
            ];
            brought(&table(), Command::Move { from: 38, to: 35 }, &events).unwrap().text
        };
        assert_eq!(told(0), "They build a new one as long as one of their tiles is free.");
        assert_eq!(
            told(2),
            "Some of their ore is yours. They build a new one as long as one of their tiles is free."
        );
    }

    #[test]
    fn a_tap_that_does_nothing_says_why() {
        let game = table();
        let state = game.state();
        let told =
            |from, at| tapped(&game, from, at, false).map(|(words, stays)| (words.name, stays)).unwrap();
        let name = |name: &str, stays| (name.to_owned(), stays);
        let water = (0..state.tiles.len()).find(|at| !state.tiles[*at].land).unwrap();
        assert_eq!(told(Some(38), water), name("Water", false));
        let near = reach(state, 38);
        let free = |at: &TileId| {
            let tile = state.tiles[*at];
            tile.land && tile.side.is_none() && !near.contains(at)
        };
        let away = (0..state.tiles.len()).find(free).unwrap();
        assert_eq!(told(Some(38), away), name("Too far", false));
        assert_eq!(
            told(None, away).0,
            if state.tiles[away].cover == Cover::Empty { "Free land" } else { "Spires" }
        );
        assert_eq!(told(None, 35), name("Blue base", true));
        assert_eq!(about(state, 39), Words::new("Rank 1", "Done for this turn."));
        assert_eq!(guarded(state, 35, Rank::One).unwrap().text, "A tower stands beside it. Needs rank 3.");
        assert_eq!(guarded(state, 35, Rank::Three), None);
        // What the tap has chosen speaks for itself.
        assert_eq!(tapped(&game, None, 87, true), None);
    }

    #[test]
    fn a_rivals_unit_says_which_rank_takes_it_and_why_not_now() {
        let start = |red: &str| {
            let first = super::super::hand::land(&format!("{red}\nstore 40 1 7"));
            Match::start(&Level { first, ..campaign().swap_remove(10) })
        };
        let text = |game: &Match, at| chosen(game, Chosen::Unit(at)).text;
        let equal = start("red 6 38-42\nblue 37\nred rank2 38\nblue rank2 37");
        assert_eq!(text(&equal, 37), "Only rank 3 takes it.");
        let land = "red 6 38-42 63 73\nred rank2 73";
        assert_eq!(text(&start(land), 87), "Rank 2 takes it.");
        assert_eq!(text(&start(&format!("{land}!")), 87), "Rank 2 takes it. Yours is done for this turn.");
        let far = start("red 6 38-42\nred rank2 41\nblue rank1 68");
        assert_eq!(text(&far, 68), "Rank 2 takes it. Yours is too far away.");
    }

    /// Planet 47, turn 2 of a blind player: the second tap on a unit out of reach did nothing and said nothing.
    #[test]
    fn a_second_tap_on_a_rivals_unit_gets_the_same_answer() {
        for (red, at, why) in [
            ("red 6 38-42\nblue 37\nred rank2 38\nblue rank2 37", 37, "Only rank 3 takes it."),
            ("red 6 38-42\nred rank2 41\nblue rank1 68", 68, "Rank 2 takes it. Yours is too far away."),
        ] {
            let first = super::super::hand::land(&format!("{red}\nstore 40 1 7"));
            let game = Match::start(&Level { first, ..campaign().swap_remove(10) });
            let own = game.answers().useful.units[0];
            let (mut play, mut shared) = (Play::scene(game), Shared::new(None));
            play.ready(&mut shared);
            play.hand(&mut shared, Some(own));
            for _ in 0..2 {
                play.hand(&mut shared, Some(at));
                assert_eq!(play.says(shared.save.playing.as_ref().unwrap()).unwrap().text, why);
            }
            // The sky ends it.
            play.hand(&mut shared, None);
            assert_eq!(play.says(shared.save.playing.as_ref().unwrap()), None);
        }
    }

    #[test]
    fn who_lacks_ore_does_not_read_of_energy() {
        for (store, name) in [("store 40 3 0", "Too little energy"), ("store 40 2 20", "Too little ore")] {
            let first = super::super::hand::land(&format!("red 6 38-42\nred rank3 38 39 41 42\n{store}"));
            let game = Match::start(&Level { first, ..campaign().swap_remove(10) });
            assert_eq!(dark(&game).unwrap().name, name);
            assert_eq!(super::super::lesson::hungry(&game).is_some(), !lacks_ore(&game));
            // And the land under a unit is not called empty.
            assert_eq!(chosen(&game, Chosen::Tile(38)).name, "Land");
        }
    }

    #[test]
    fn a_key_that_refuses_says_what_is_missing() {
        let game = table();
        let hand = |chosen| Hand { chosen: Some(chosen), ..Hand::default() };
        let text = |chosen, what| refused(&game, &hand(chosen), Press::Buy(what)).unwrap().text;
        assert_eq!(text(Chosen::Tile(40), Purchase::Unit), "Costs 4 ore, you have 1.");
        assert_eq!(text(Chosen::Unit(63), Purchase::Rank3), "Costs 2 ore, you have 1.");
        let buying = Hand { buying: Some(Purchase::Unit), ..hand(Chosen::Tile(40)) };
        assert_eq!(pressed(&game, &buying, None).unwrap().name, "Unit");
        assert_eq!(pressed(&game, &hand(Chosen::Tile(40)), None), None);
    }

    /// Words that no level before this one may write.
    #[test]
    fn nothing_is_written_before_its_level() {
        const NEW: [(&str, usize); 12] = [
            ("ore", 2),
            ("Units come", 2),
            ("Blue", 3),
            ("ank 2", 3),
            ("energy", 5),
            ("anels", 5),
            ("rill", 6),
            ("pires", 7),
            ("ank 3", 8),
            ("Move again", 99),
            ("ower", 99),
            ("Crossing", 22),
        ];
        for (number, level) in (1..).zip(campaign()) {
            let mut game = Match::start(&level);
            for step in 0..12 {
                let state = game.state();
                let tiles = 0..state.tiles.len();
                let mut told: Vec<Words> =
                    tiles.flat_map(|at| [about(state, at), ground(state, at)]).collect();
                told.extend(state.allow.iter().map(|what| thing(state, *what)));
                told.push(goal(&game));
                for Words { name, text, .. } in told {
                    for (word, from) in NEW {
                        // A rival may have what the player has not.
                        let text = text.replace("Only rank 3 takes", "");
                        let early = number < from && (name.contains(word) || text.contains(word));
                        assert!(!early, "level {number}: {name}: {text}");
                    }
                }
                if state.winner.is_some() {
                    break;
                }
                let commands = legal(state);
                let any = commands[step * 31 % commands.len()];
                game.send(if step % 4 == 3 { Command::End } else { any }).unwrap();
                while game.rival().is_some() {}
            }
        }
    }

    #[test]
    fn it_comes_with_a_tap_and_goes_by_itself_or_with_the_next_one() {
        let mut game = Game::scene("unit").unwrap();
        game.input(Input::Still(true));
        game.input(Input::Screen(PHONE));
        game.frame(0.0);
        let told = |game: &Game, name: &str| game.said().lines().any(|line| line.starts_with(name));
        assert!(told(&game, "Rank 1. Takes land"));
        let press = |game: &mut Game, name: &str| {
            let at = game.controls().iter().position(|control| control.name == name).unwrap();
            game.input(Input::Control(at));
            game.frame(0.0);
        };
        press(&mut game, "Goal");
        assert!(told(&game, "Goal. Hold "));
        // The sky.
        for input in
            [Input::Press { id: 1, x: 30.0, y: 1100.0 }, Input::Release { id: 1, x: 30.0, y: 1100.0 }]
        {
            game.input(input);
        }
        game.frame(0.0);
        assert!(!told(&game, "Goal. Hold ") && !told(&game, "Rank 1. "));

        let mut line = Line::default();
        line.answer(Some((far(), false)));
        line.step(2.9);
        assert_eq!(line.note(), Some(far()));
        line.step(0.1);
        assert_eq!(line.note(), None);
    }
}
