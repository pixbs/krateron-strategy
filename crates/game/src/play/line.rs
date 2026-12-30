//! The words on the plate above the keys: what the chosen thing is, and why a tap did nothing.
//! Its words: `docs/interface.md`, "Words". It names nothing this planet does not have.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use kit::Picture;
use kit::plate::Told;
use rules::{
    Command, Cover, DRILL_EATS, Event, Figure, Goal, HIGH_EATS, Level, Purchase, Rank, Refusal, Side, Skill,
    State, Store, Tile, TileId, Unit, apply, campaign, drill_gives, guard, income, learnable, needs,
    neighbours, range,
};

use super::figure;
use super::hand::{Hand, pays};
use super::hud::{Chosen, Press};
use super::lost;
use super::rival;
use crate::controls;
use crate::match_::{Lost, Match, PLAYER, knows, knows_energy};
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
        self.shown.iter().map(|Words { name, text, .. }| format!("{name}. {text}")).collect()
    }
}

/// `a, b and c`.
fn list(parts: &[&str]) -> String {
    match parts {
        [all @ .., last] if !all.is_empty() => format!("{} and {last}", all.join(", ")),
        _ => parts.concat(),
    }
}

/// Whether this planet has the thing: to buy, or on a tile.
fn has(state: &State, what: Purchase, cover: Cover) -> bool {
    knows(state, what) || state.tiles.iter().any(|tile| tile.cover == cover)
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

/// Said before it is paid.
const RAISING: &str = "Raising is its move.";

/// What a unit of this rank enters: R-UNIT-05 to R-UNIT-07.
fn takes(state: &State, rank: Rank) -> String {
    let mut parts = Vec::new();
    match rank {
        Rank::One => {
            parts.push("land");
            if state.tiles.iter().any(|tile| tile.cover == Cover::Spires) {
                parts.push("spires");
            }
            if has(state, Purchase::Panels, Cover::Panels) {
                parts.push("panels");
            }
        }
        Rank::Two => {
            parts.push("rank 1");
            if has(state, Purchase::Drill, Cover::Drill) {
                parts.push("drills");
            }
            parts.push("bases");
        }
        Rank::Three if has(state, Purchase::High, Cover::High) => parts.push("all but a high tower"),
        Rank::Three => parts.push("everything"),
    }
    list(&parts)
}

/// An own unit that can still act.
fn unit(state: &State, rank: Rank) -> String {
    let tower = match rank {
        Rank::One | Rank::Two if has(state, Purchase::Tower, Cover::Tower) => " A tower stops it.",
        Rank::Three => " Eats 2 energy and 1 ore.",
        _ => "",
    };
    format!("Takes {}.{tower}", takes(state, rank))
}

fn water(state: &State) -> Words {
    let crossing = learnable(state, PLAYER).contains(&Skill::Crossing);
    let more = if crossing { " Crossing steps over one tile." } else { "" };
    Words::new("Water", format!("Nobody walks here.{more}"))
}

/// Which rank of the player takes what lies there.
fn taken(state: &State, at: TileId, it: &str) -> String {
    match needs(state, at, PLAYER) {
        None => format!("Nobody takes {it} while the high tower has energy."),
        Some(Rank::One) => format!("Any unit takes {it}."),
        Some(rank) if !has_rank(state, rank) => {
            format!("Only rank {} takes {it}. You have none here.", rank as u8)
        }
        Some(Rank::Three) => format!("Only rank 3 takes {it}."),
        Some(rank) => format!("Rank {} takes {it}.", rank as u8),
    }
}

/// `Blue`.
fn side(side: Side) -> Named {
    match side {
        Side::Red => named!("side.red"),
        Side::Yellow => named!("side.yellow"),
        Side::Green => named!("side.green"),
        Side::Blue => named!("side.blue"),
    }
}

pub(crate) fn owner(side: Side) -> String {
    self::side(side).text.into()
}

/// The unit on this tile, else the tile.
fn about(state: &State, at: TileId) -> Words {
    let Some(here) = state.tiles[at].unit else { return ground(state, at) };
    let rank = here.rank as u8;
    match here.side {
        PLAYER if here.acted => Words::new(format!("Rank {rank}"), "Done for this turn."),
        PLAYER if apply(state, Command::Rank(at)).is_ok() => {
            Words::new(format!("Rank {rank}"), format!("Takes {}. {RAISING}", takes(state, here.rank)))
        }
        PLAYER => Words::new(format!("Rank {rank}"), unit(state, here.rank)),
        side => Words::new(format!("{}, rank {rank}", owner(side)), taken(state, at, "it")),
    }
}

fn thing_of(cover: Cover) -> &'static str {
    match cover {
        Cover::Empty | Cover::Spires => "land",
        Cover::Base => "base",
        Cover::Panels => "panels",
        Cover::Drill => "drill",
        Cover::Tower => "tower",
        Cover::High => "high tower",
    }
}

fn ground(state: &State, at: TileId) -> Words {
    let tile = state.tiles[at];
    if !tile.land {
        return water(state);
    }
    if tile.cover == Cover::Spires {
        return Words::new("Spires", "Give nothing and spread. Walk in to clear them.");
    }
    if tile.side == Some(PLAYER) {
        return own(state, tile.cover);
    }
    let thing = thing_of(tile.cover);
    let mut text = taken(state, at, if tile.cover == Cover::Panels { "them" } else { "it" });
    if tile.cover == Cover::Base && text.ends_with("it.") {
        text = text.replace("it.", "it, and a quarter of its ore.");
    }
    Words::new(format!("{} {thing}", tile.side.map_or("Free".into(), owner)), text)
}

/// A tile of the player and what stands on it.
fn own(state: &State, cover: Cover) -> Words {
    let energy = knows_energy(state);
    match cover {
        Cover::Empty | Cover::Spires => {
            let gives = if energy { "Gives 1 energy a turn." } else { "Your units walk here." };
            let tower = if knows(state, Purchase::Tower) { " A tower guards land beside it." } else { "" };
            Words::new("Empty land", format!("{gives}{tower}"))
        }
        Cover::Base => {
            let gives = match (has_ore(state), energy) {
                (true, true) => "Gives 1 ore and 1 energy a turn.",
                (true, false) => "Gives 1 ore a turn.",
                _ => "The seat of your land.",
            };
            let units = if knows(state, Purchase::Unit) { " Units come from here." } else { "" };
            Words::new("Base", format!("{gives}{units}"))
        }
        Cover::Panels => Words::new("Panels", "Give 2 energy a turn."),
        Cover::Drill => {
            let ore = drill_gives(state, PLAYER);
            Words::new("Drill", format!("Turns 3 energy into {ore} ore a turn."))
        }
        Cover::Tower => Words::new("Tower", "Stops rank 1 and 2, here and beside it."),
        Cover::High => Words::new(
            "High tower",
            format!("Stops all, here and beside it. Needs {HIGH_EATS} energy a turn."),
        ),
    }
}

/// A thing on a key.
fn thing(state: &State, what: Purchase) -> Words {
    let (name, text) = match what {
        Purchase::Unit => ("Unit", unit(state, Rank::One)),
        Purchase::Rank2 => ("Rank 2", format!("It takes {}. {RAISING}", takes(state, Rank::Two))),
        Purchase::Rank3 => {
            ("Rank 3", format!("Takes {}, and eats 1 ore a turn. {RAISING}", takes(state, Rank::Three)))
        }
        Purchase::Panels => ("Panels", "Build panels. They give 2 energy a turn.".to_owned()),
        Purchase::Drill => {
            ("Drill", format!("Build drills. They turn 3 energy into {} ore.", drill_gives(state, PLAYER)))
        }
        Purchase::Tower => ("Tower", "Stops rank 1 and 2, on its tile and beside it.".to_owned()),
        Purchase::High => ("High tower", "Raise a tower. It stops all, while you have energy.".to_owned()),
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
            change += income(Cover::Panels);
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
    Words::new("Move again", format!("A unit moves once more for {energy} energy."))
}

/// So many turns from now.
pub(crate) fn within(turns: u32) -> String {
    if turns == 1 { "next turn".into() } else { format!("in {turns} turns") }
}

/// At the start of the player's turn: whose turns run, that the own land was cut, and what was lost.
pub(crate) fn news(game: &Match) -> Option<Words> {
    let state = game.state();
    let warns = rival::counts(state).map(|(side, left)| {
        let name = format!("{} wins {}", owner(side), within(left));
        Words::new(name, "Take more land than they can take back.")
    });
    // Units that fell with their land are told first.
    let cut = || game.lost().cut_off.is_empty().then_some(game.lost().cut?);
    let cut = || cut().map(|_| Words::new("Your land is cut", CUT));
    warns.or_else(cut).or_else(|| lost(game)).or_else(|| holds(game))
}

/// The goal is met.
pub(crate) fn offer() -> Words {
    Words::new("You can win", "Win now, or play on until the whole planet is yours.")
}

const CUT: &str = "Each part has its own base and store. Join them.";

/// So long the player's land has still to be held, if it is enough.
pub(crate) fn more(game: &Match) -> Option<String> {
    let Goal::Land { turns, .. } = game.state().goal else { return None };
    let held = game.answers().forecast.state.streak[PLAYER as usize];
    let left = turns.checked_sub(held).filter(|left| held > 0 && *left > 0)?;
    Some(if left == 1 { "1 more turn".into() } else { format!("{left} more turns") })
}

/// The player has enough land, and it has to be held.
fn holds(game: &Match) -> Option<Words> {
    more(game).map(|more| Words::new("Enough land", format!("Hold it for {more}, then you win.")))
}

/// What was bought costs more the next time.
pub(crate) fn climbs(game: &Match, command: Command) -> Option<Words> {
    let (what, at, name) = match command {
        Command::Unit(at) | Command::Beyond { at, .. } => (Purchase::Unit, at, "unit"),
        Command::Panels(at) => (Purchase::Panels, at, "panels"),
        Command::Drill(at) => (Purchase::Drill, at, "drill"),
        _ => return None,
    };
    let price = rules::price(game.state(), what, at)?;
    let verb = if what == Purchase::Panels { "cost" } else { "costs" };
    Some(Words::new("Prices climb", format!("The next {name} {verb} {price} ore. Each one you have adds 1.")))
}

/// What the player's own command brought that needs a word: a base that founds itself, enough land, a raised unit.
pub(crate) fn brought(game: &Match, command: Command, events: &[Event]) -> Option<Words> {
    let base = events.iter().find_map(|event| match *event {
        Event::BaseMoved { side, .. } if side != PLAYER => Some(Words::new(
            format!("{} lost a base", owner(side)),
            "Good: some of their ore is yours. They found a new one.",
        )),
        Event::BaseFounded { side, .. } if side != PLAYER => Some(Words::new(
            format!("{} is cut in two", owner(side)),
            if knows_energy(game.state()) {
                "1 ore more for them. Good if their units starve there."
            } else {
                "Bad for you: the new base gives them 1 ore more."
            },
        )),
        Event::Fell { ref units, side, .. } if side != PLAYER && !units.is_empty() => {
            let units = counted(units.len(), "unit");
            Some(Words::new(format!("{} lost {units}", owner(side)), format!("Cut off, {NO_ROOM}.")))
        }
        _ => None,
    });
    let raised = || {
        let Command::Rank(at) = command else { return None };
        let rank = game.state().tiles[at].unit?.rank as u8;
        Some(Words::new(format!("Rank {rank}"), "Raising was its move. It acts again next turn."))
    };
    base.or_else(|| holds(game)).or_else(raised)
}

const NO_ROOM: &str = "with no room for a base";

/// `1 unit`, `2 units`.
fn counted(count: usize, what: &str) -> String {
    format!("{count} {what}{}", if count == 1 { "" } else { "s" })
}

/// A list as one says it: 1 unit, 2 tiles and 1 base.
fn listed(parts: &[String]) -> String {
    match parts {
        [first @ .., last] if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => parts.concat(),
    }
}

/// Who took it: Blue's rank 2.
fn taker(unit: &Unit) -> String {
    format!("{}'s rank {}", owner(unit.side), unit.rank as u8)
}

/// All that rivals took since the last own turn, and units that had no energy. Until the first own action.
pub(crate) fn lost(game: &Match) -> Option<Words> {
    told(lost::open(game)?)
}

fn told(lost: &Lost) -> Option<Words> {
    let (units, tiles, bases) = (lost.units.len(), lost.land.len(), lost.bases.len());
    let (count, dark, cut_off) = (units + tiles + bases, lost.dark.len(), lost.cut_off.len());
    let gone = [
        (units, word!("lost.units", units = units)),
        (tiles, word!("lost.tiles", tiles = tiles)),
        (bases, word!("lost.bases", bases = bases)),
    ];
    let gone: Vec<_> = gone.into_iter().filter(|(count, _)| *count > 0).map(|(_, words)| words).collect();
    // By name: blue, green, yellow.
    let taker = |(.., unit): &(TileId, Tile, Unit)| (Reverse(unit.side as usize), unit.rank);
    let takers: BTreeSet<_> = lost.taken.iter().map(taker).collect();
    let takers = takers.into_iter().map(|(at, rank)| (side(Side::ALL[at.0]), rank as u8));
    let takers: Vec<_> = takers.collect();
    // All units that were not dark fell with their land.
    let all_cut = cut_off > 0 && cut_off + dark == units;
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
        _ if dark == count => word!("lost.dark", count = count),
        _ => word!("lost.dark-some", units = dark),
    };
    let gone = word!("lost.all", list = words::list(&gone));
    (count > 0).then(|| Words::new(word!("lost.name"), words::sentences([gone, took, fell, starved])))
}

/// What stood on a tile and who took it. `there`: he still stands there and has his name on the plate.
fn took(stood: &Tile, unit: &Unit, there: bool) -> String {
    let rank = stood.unit.map(|unit| format!("rank {}", unit.rank as u8));
    let cover = (stood.cover != Cover::Empty || rank.is_none()).then(|| thing_of(stood.cover).to_owned());
    let who = if there { "It".into() } else { taker(unit) };
    format!("{who} took your {}.", listed(&rank.into_iter().chain(cover).collect::<Vec<_>>()))
}

/// These words about a tile, after what the player lost there.
fn since(game: &Match, at: TileId, words: Words) -> Words {
    let Some(lost) = lost::open(game) else { return words };
    let state = game.state();
    let text = if let Some((_, stood, unit)) = lost.taken.iter().find(|(tile, ..)| *tile == at) {
        took(stood, unit, state.tiles[at].unit.is_some_and(|now| now.side == unit.side))
    } else if lost.bases.iter().any(|(_, to)| *to == at) {
        "Your base fell. A new one stands here.".into()
    } else if lost.dark.contains(&at) {
        "Your unit had no energy.".into()
    } else if lost.cut_off.contains(&at) {
        format!("Your unit was cut off, {NO_ROOM}.")
    } else if lost.land.contains(&at) {
        "It was yours a turn ago.".into()
    } else {
        return words;
    };
    // On own land the keys say the rest.
    let more = if state.tiles[at].side == Some(PLAYER) { String::new() } else { format!(" {}", words.text) };
    Words::new(words.name, text + &more)
}

fn starves(units: usize) -> Words {
    let go = if units == 1 { "unit goes" } else { "units go" };
    Words::new("Too little energy", format!("{units} {go} dark at the end of this turn."))
}

fn dear(price: i32, what: &str, there: i32) -> Words {
    Words::new("Too dear", format!("Costs {price} {what}, you have {there}."))
}

/// What the player has in hand.
pub(crate) fn chosen(game: &Match, chosen: Chosen) -> Words {
    match chosen {
        Chosen::Unit(at) => since(game, at, foe(game, None, at).unwrap_or_else(|| about(game.state(), at))),
        Chosen::Tile(at) if game.state().tiles[at].cover == Cover::Base && pays(game, at) => {
            since(game, at, Words::new("Base", "On your land it can still move. On new land it has moved."))
        }
        Chosen::Tile(at) => since(game, at, ground(game.state(), at)),
    }
}

/// Nothing is chosen, and units will starve.
pub(crate) fn dark(game: &Match) -> Option<Words> {
    let count = game.answers().dark.len();
    (count > 0 && knows_energy(game.state())).then(|| starves(count))
}

/// The turn of a rival.
pub(crate) fn his(state: &State) -> Words {
    Words::new(owner(state.side), "They move now.")
}

/// The key under the finger or the pointer, or the one that still looks for its tile.
pub(crate) fn pressed(game: &Match, hand: &Hand, press: Option<Press>) -> Option<Words> {
    let words = match (press, hand.buying) {
        (Some(Press::Buy(what)), _) => thing(game.state(), what),
        (Some(Press::Again(at)), _) => {
            let (next, _) = apply(game.state(), Command::Again(at)).ok()?;
            again(energy(game.state()) - energy(&next))
        }
        (_, Some(what)) => thing(game.state(), what),
        _ => return None,
    };
    let [dark, _] = hand.starved(game, press);
    Some(if dark.len() > game.answers().dark.len() { starves(dark.len()) } else { words })
}

/// Of all realms together.
fn energy(state: &State) -> i32 {
    state.stores.values().map(|store| store.energy).sum()
}

/// Why this key did nothing.
pub(crate) fn refused(game: &Match, hand: &Hand, press: Press) -> Option<Words> {
    let state = game.state();
    match press {
        Press::Again(at) => match apply(state, Command::Again(at)) {
            Err(Refusal::LacksEnergy { price, energy }) => Some(dear(price, "energy", energy)),
            _ => None,
        },
        Press::Buy(what) => {
            let (Chosen::Unit(at) | Chosen::Tile(at)) = hand.chosen?;
            let holding = game.answers().holding(at)?;
            let price = holding.prices.iter().find(|(known, _)| *known == what)?.1;
            Some(dear(price, "ore", state.stores.get(&holding.realm.base?)?.ore))
        }
        _ => None,
    }
}

fn far() -> Words {
    Words::new("Too far", "A unit walks through your land, then one step out.")
}

/// Which tower beside this tile keeps a unit of this rank out: R-GRD-01.
fn guarded(state: &State, at: TileId, rank: Rank) -> Option<Words> {
    let side = state.tiles[at].side.filter(|side| *side != PLAYER)?;
    let guards = neighbours(state.n, at).iter().filter_map(|&near| Some((guard(state, near, side)?, near)));
    let (_, near) = guards.max_by_key(|(strong, _)| *strong).filter(|(strong, _)| *strong >= rank)?;
    let by = if state.tiles[near].cover == Cover::High { "A high tower" } else { "A tower" };
    let need = match needs(state, at, PLAYER) {
        None => " Nobody gets in while it has energy.".into(),
        Some(rank) => format!(" Needs rank {}.", rank as u8),
    };
    Some(Words::new("Guarded", format!("{by} stands beside it.{need}")))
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
    let why = if units.iter().all(|(_, unit)| unit.acted) { "done for this turn" } else { "too far away" };
    let are = if units.len() == 1 { "is" } else { "are" };
    let Words { name, text, .. } = about(state, at);
    Some(Words::new(name, format!("{text} Yours {are} {why}.")))
}

/// What a tap on this tile is told, and whether that stays until the next tap. `from`: the own unit that was
/// to go there. `holds`: the tap has chosen something, and that speaks for itself.
pub(crate) fn tapped(game: &Match, from: Option<TileId>, at: TileId, holds: bool) -> Option<(Words, bool)> {
    let state = game.state();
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
    Words::new("Not there", "Nothing was bought.")
}

/// What wins, in real numbers.
pub(crate) fn goal(game: &Match) -> Words {
    let state = game.state();
    let income = game.answers().forecast.events.iter().filter_map(|event| match event {
        Event::Income { change, .. } => Some(*change),
        _ => None,
    });
    let text = match state.goal {
        Goal::Land { percent, turns } => {
            let count = |fits: &dyn Fn(&Tile) -> bool| state.tiles.iter().filter(|tile| fits(tile)).count();
            let (land, own) = (count(&|tile| tile.land), count(&|tile| tile.side == Some(PLAYER)));
            let left = count(&|tile| tile.side.is_some_and(|side| side != PLAYER));
            let wanted = (percent as usize * land).div_ceil(100);
            let turns = if turns > 1 { format!(" for {turns} turns") } else { String::new() };
            if percent == 100 && left > 0 {
                let whose =
                    if let [_, rival] = state.sides[..] { controls::name(rival) } else { "the others" };
                let are = if left == 1 { "is" } else { "are" };
                format!("Take every tile of {whose}. {left} {are} left.")
            } else {
                format!("Hold {wanted} of {land} tiles{turns}. You hold {own}.")
            }
        }
        Goal::Ore(wanted) => {
            format!("Make {wanted} ore a turn. You make {}.", income.map(|change| change.ore).sum::<i32>())
        }
        Goal::Energy(wanted) => {
            format!(
                "Make {wanted} energy a turn. You make {}.",
                income.map(|change| change.energy).sum::<i32>()
            )
        }
    };
    Words::new("Goal", text)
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
            state.tiles[HERE].unit = side.map(|side| Unit { side, rank, born: 0, acted });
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
    all.extend([again(3), starves(1), starves(12), dear(14, "ore", 12), dear(3, "energy", 1)]);
    all.push(Words::new("Yellow wins next turn", "Take more land than they can take back."));
    all.push(Words::new("Yellow is cut in two", "1 ore more for them. Good if their units starve there."));
    all.push(Words::new("Yellow lost a base", "Good: some of their ore is yours. They found a new one."));
    all.push(Words::new("Yellow lost 12 units", format!("Cut off, {NO_ROOM}.")));
    all.push(Words::new("Your land is cut", CUT));
    all.push(offer());
    let by = |side, rank| Unit { side, rank, born: 0, acted: true };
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
        all.extend(told(&Lost { units, land, bases, taken, cut_off, dark, ..Lost::default() }));
    }
    all.push(Words::new("Yellow, rank 3", format!("{} Rank 3 takes it.", took(&stood, &yellow, true))));
    all.push(Words::new("Yellow's high tower", format!("{} Rank 3 takes it.", took(&stood, &yellow, false))));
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
    ];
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
