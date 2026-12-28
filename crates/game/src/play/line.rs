//! The line below the store: what the chosen thing is, and why a tap did nothing.
//! Its words: `docs/interface.md`, "Words". It names nothing this planet does not have.

use kit::column;
use kit::{Picture, Tone, plate, text};
use rules::{
    Command, Cover, Event, Goal, Level, Purchase, Rank, Refusal, Side, Skill, State, Tile, TileId, Unit,
    apply, campaign, drill_gives, guard, learnable, needs, neighbours, reach,
};

use super::hand::{HIS_BASE, Hand};
use super::hud::{Chosen, Press, Zones};
use super::lost::Loss;
use super::rival;
use crate::controls;
use crate::match_::{Match, PLAYER, knows, knows_energy};
use crate::place::{Shared, Still};
use crate::scenes::Scene;
use crate::sound::Sound;
use crate::{Control, Input};

type Seen<'a> = &'a dyn Fn([i32; 2]) -> usize;

/// From the edge of the plate to its words.
const MARGIN: i32 = 7;
/// Beside the store the plate is no narrower than this.
const NARROW: i32 = 110;
/// So much of a rival's base is its roof: who sees the rest knows it.
const ROOF: usize = 200 * HIS_BASE;
/// From the upper edge of the columns to above what stands on them.
const THINGS: i32 = 48;
/// Seconds the reason of a tap that did nothing stays.
const STAYS: f64 = 3.0;

/// A name, and what it is good for. The last word of Whin has no name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Words {
    name: String,
    text: String,
}

impl Words {
    pub fn new(name: impl Into<String>, text: impl Into<String>) -> Self {
        Self { name: name.into(), text: text.into() }
    }
}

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
    /// The finger that came down on the goal.
    held: Option<u32>,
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

    pub fn note(&self) -> Option<Words> {
        self.note.as_ref().map(|note| note.words.clone())
    }

    /// What is wanted there now. True if it has to be drawn anew.
    pub fn show(&mut self, wanted: Option<Words>) -> bool {
        let new = self.shown != wanted;
        self.shown = wanted;
        new
    }

    /// `sky`: from the store to what stands to its right. `seen`: how much a pixel counts that the plate would hide.
    pub fn draw(&self, picture: &mut Picture, zones: &Zones, sky: [i32; 2], seen: Seen) {
        if let Some(words) = &self.shown {
            draw(picture, clear(zones, sky, seen, words), words);
        }
    }

    /// The goal says itself in words. True if it took the touch: then nobody else gets it.
    pub fn input(&mut self, shared: &mut Shared, input: Input) -> bool {
        let zones = Zones::new(&shared.screen);
        let Some(game) = shared.save.playing.as_ref().filter(|game| own_turn(game)) else { return false };
        let hits = |x, y| {
            let ((x, y), [left, top, width, height]) = (zones.pixel(x, y), goal_place(&zones));
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        match input {
            Input::Press { id, x, y } if self.held.is_none() && hits(x, y) => self.held = Some(id),
            Input::Move { id, .. } if self.held == Some(id) => {}
            Input::Release { id, x, y } if self.held == Some(id) => {
                self.held = None;
                if hits(x, y) {
                    self.answer(Some((goal(game), true)));
                    shared.output.sounds.push(Sound::Tap);
                }
            }
            Input::Cancel { id } if self.held == Some(id) => self.held = None,
            _ => return false,
        }
        true
    }

    /// Seconds until a note goes.
    pub fn next(&self) -> Option<f64> {
        self.note.as_ref()?.left
    }

    pub fn controls(&self, shared: &Shared, zones: &Zones) -> Vec<Control> {
        let on = shared.save.playing.as_ref().is_some_and(own_turn);
        let goal = Control { name: "Goal".into(), place: goal_place(zones), on };
        if on { vec![goal] } else { Vec::new() }
    }

    /// `Game::said`, behind what the match says.
    pub fn said(&self) -> Vec<String> {
        let said = |Words { name, text }: &Words| match name.as_str() {
            "" => text.clone(),
            name => format!("{name}. {text}"),
        };
        self.shown.iter().map(said).collect()
    }
}

fn own_turn(game: &Match) -> bool {
    game.state().side == PLAYER && game.state().winner.is_none()
}

/// The left upper corner of the line and its width.
fn place(zones: &Zones) -> [i32; 3] {
    if zones.upright { [4, zones.top + 56, 190] } else { [4, 24, 178] }
}

/// Its usual place, else beside the store: what hides less of `seen`. If both hide more than a roof, also above the
/// columns, where mostly own land lies.
fn clear(zones: &Zones, [left, right]: [i32; 2], seen: Seen, words: &Words) -> [i32; 3] {
    let usual @ [x, _, width] = place(zones);
    let beside = [left + 6, zones.top + 27, (right - left - 12).min(width)];
    let above = zones.height - column::up(zones.big, zones.bottom) - THINGS - height(words, width);
    let hides = |at: &[i32; 3]| hides(*at, seen, words);
    let fits = zones.upright && beside[2] >= NARROW;
    let best = if fits && hides(&beside) < hides(&usual) { beside } else { usual };
    if hides(&best) > ROOF {
        [best, [x, above, width]].into_iter().min_by_key(hides).unwrap_or(best)
    } else {
        best
    }
}

/// What the plate hides if it stands there.
fn hides([x, y, width]: [i32; 3], seen: Seen, words: &Words) -> usize {
    let spots = (y..y + height(words, width)).flat_map(|y| (x..x + width).map(move |x| [x, y]));
    spots.map(seen).sum()
}

/// Where a finger hits the goal: above the pause sign.
fn goal_place(zones: &Zones) -> [i32; 4] {
    let width = (zones.width - 24).min(217);
    [(zones.width - width) / 2, zones.top, width, 24]
}

/// The second sentence begins a row of its own where that takes no more rows. Else two rows are as even as they can be.
fn even(words: &str, room: i32) -> String {
    let rows = text::rows(words, room);
    let apart = words.replacen(". ", ".|", 1);
    let halves = match text::broken(words, room, false) {
        (first, Some(second)) => format!("{first}|{second}"),
        (all, None) => all.to_owned(),
    };
    let fits = |text: &String| text != words && text::rows(text, room) <= rows;
    [apart, halves].into_iter().find(fits).unwrap_or(words.to_owned())
}

/// From the upper edge of the plate to its text.
fn above(name: &str) -> i32 {
    if name.is_empty() { MARGIN } else { 21 }
}

/// Of the plate with these words.
fn height(Words { name, text }: &Words, width: i32) -> i32 {
    let room = width - 2 * MARGIN;
    above(name) + text::rows(&even(text, room), room) * text::line_height(false) + 3
}

/// The plate with these words. Gives its height.
fn draw(picture: &mut Picture, [x, y, width]: [i32; 3], words: &Words) -> i32 {
    let (Words { name, text }, height) = (words, height(words, width));
    let room = width - 2 * MARGIN;
    let text = even(text, room);
    plate::plate(picture, [x, y, width, height]);
    if !name.is_empty() {
        text::line(picture, name, x + MARGIN, y + 6, false, Tone::Night);
        picture.fill(x + MARGIN, y + 17, text::width(name, false), 1, Tone::Night);
    }
    text::words(picture, &text, x + MARGIN, y + above(name), room, Tone::Night);
    height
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
        Rank::Three => parts.push("everything"),
    }
    list(&parts)
}

/// An own unit that can still act.
fn unit(state: &State, rank: Rank) -> String {
    let tower = match rank {
        Rank::One if has(state, Purchase::Tower, Cover::Tower) => " A tower stops it.",
        Rank::Two if has(state, Purchase::High, Cover::High) => " A high tower stops it.",
        Rank::Three => " Eats 2 energy and 1 ore a turn.",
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
        None => format!("Any unit takes {it}."),
        Some(rank) if !has_rank(state, rank) => "Too strong for your units.".into(),
        Some(Rank::Three) => format!("Only rank 3 takes {it}."),
        Some(rank) => format!("Rank {} takes {it}.", rank as u8),
    }
}

/// `Blue`.
pub(crate) fn owner(side: Side) -> String {
    let name = controls::name(side);
    name[..1].to_uppercase() + &name[1..]
}

/// The unit on this tile, else the tile.
fn about(state: &State, at: TileId) -> Words {
    let Some(here) = state.tiles[at].unit else { return ground(state, at) };
    let rank = here.rank as u8;
    match here.side {
        PLAYER if here.acted => Words::new(format!("Rank {rank}"), "Done for this turn."),
        PLAYER => Words::new(format!("Rank {rank}"), unit(state, here.rank)),
        side => Words::new(format!("{}, rank {rank}", owner(side)), taken(state, at, "it")),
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
    let thing = match tile.cover {
        Cover::Empty | Cover::Spires => "land",
        Cover::Base => "base",
        Cover::Panels => "panels",
        Cover::Drill => "drill",
        Cover::Tower => "tower",
        Cover::High => "high tower",
    };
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
        Cover::Tower => Words::new("Tower", "Stops rank 1, here and beside it."),
        Cover::High => Words::new("High tower", "Stops rank 1 and 2, here and beside it. Eats 1 energy."),
    }
}

/// A thing on a column.
fn thing(state: &State, what: Purchase) -> Words {
    let (name, text) = match what {
        Purchase::Unit => ("Unit", unit(state, Rank::One)),
        Purchase::Rank2 => ("Rank 2", format!("Raise a unit. It takes {}.", takes(state, Rank::Two))),
        Purchase::Rank3 => ("Rank 3", "Takes everything, and eats 1 ore a turn.".to_owned()),
        Purchase::Panels => ("Panels", "Build panels. They give 2 energy a turn.".to_owned()),
        Purchase::Drill => {
            ("Drill", format!("Build drills. They turn 3 energy into {} ore.", drill_gives(state, PLAYER)))
        }
        Purchase::Tower => ("Tower", "Guards its tile and those beside it, like rank 1.".to_owned()),
        Purchase::High if has_rank(state, Rank::Three) => {
            ("High tower", "Raise a tower. Only rank 3 walks past it.".to_owned())
        }
        Purchase::High => ("High tower", "Raise a tower. It stops rank 2 too.".to_owned()),
    };
    Words::new(name, text)
}

fn again(energy: i32) -> Words {
    Words::new("Move again", format!("A unit moves once more for {energy} energy."))
}

/// So many turns from now.
pub(crate) fn within(turns: u32) -> String {
    if turns == 1 { "next turn".into() } else { format!("in {turns} turns") }
}

/// At the start of the player's turn: whose turns run, and that the own land was cut.
pub(crate) fn news(game: &Match) -> Option<Words> {
    let state = game.state();
    let warns = rival::counts(state).map(|(side, left)| {
        let name = format!("{} wins {}", owner(side), within(left));
        Words::new(name, "Take more land than he can take back.")
    });
    let cut = || game.lost().cut.map(|_| Words::new("Your land is cut", CUT));
    warns.or_else(cut).or_else(|| holds(game))
}

const CUT: &str = "Each part has its own base and store. Join them.";

/// The player has enough land, and it has to be held.
fn holds(game: &Match) -> Option<Words> {
    let Goal::Land { turns, .. } = game.state().goal else { return None };
    let held = game.answers().forecast.state.streak[PLAYER as usize];
    let left = turns.checked_sub(held).filter(|left| held > 0 && *left > 0)?;
    let more = if left == 1 { "1 more turn".into() } else { format!("{left} more turns") };
    Some(Words::new("Enough land", format!("Hold it for {more}, then you win.")))
}

/// What the player's own command brought that needs a word: a base that founds itself, enough land.
pub(crate) fn brought(game: &Match, events: &[Event]) -> Option<Words> {
    let base = events.iter().find_map(|event| match *event {
        Event::BaseMoved { side, .. } if side != PLAYER => Some(Words::new(
            format!("{} lost his base", owner(side)),
            "Good: some of his ore is yours. He founds a new one.",
        )),
        Event::BaseFounded { side, .. } if side != PLAYER => Some(Words::new(
            format!("{} is cut in two", owner(side)),
            if knows_energy(game.state()) {
                "1 ore more for him. Good if his units starve there."
            } else {
                "Bad for you: the new base gives him 1 ore more."
            },
        )),
        _ => None,
    });
    base.or_else(|| holds(game))
}

/// What a column of losses counts.
pub(crate) fn lost(loss: Loss, count: usize) -> Words {
    let (name, one, more) = match loss {
        Loss::Units => ("Unit lost", "unit is gone.", "units are gone."),
        Loss::Land => ("Land lost", "tile was yours a turn ago.", "tiles were yours a turn ago."),
        Loss::Bases => ("Base moved", "base fell. A new one stands here.", "bases fell. New ones stand."),
    };
    Words::new(name, format!("{count} {}", if count == 1 { one } else { more }))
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
        Chosen::Unit(at) => about(game.state(), at),
        Chosen::Tile(at) => ground(game.state(), at),
    }
}

/// The column under the finger or the pointer, or the one that still looks for its tile.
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

/// Why the column in this place, 1 to 3, did nothing.
pub(crate) fn refused(game: &Match, hand: &Hand, place: usize) -> Option<Words> {
    let state = game.state();
    let (Chosen::Unit(at) | Chosen::Tile(at)) = hand.chosen?;
    let tile = state.tiles[at];
    let what = match (hand.chosen?, place) {
        (Chosen::Unit(_), 1) => {
            let Err(Refusal::LacksEnergy { price, energy }) = apply(state, Command::Again(at)) else {
                return None;
            };
            return Some(dear(price, "energy", energy));
        }
        (Chosen::Unit(_), _) if tile.unit?.acted => return Some(about(state, at)),
        (Chosen::Unit(_), _) if tile.unit?.rank == Rank::One => Purchase::Rank2,
        (Chosen::Unit(_), _) => Purchase::Rank3,
        (_, 1) if tile.cover == Cover::Tower => Purchase::High,
        (_, 1) if tile.cover == Cover::Empty && knows(state, Purchase::Tower) => Purchase::Tower,
        (_, 1) => Purchase::Unit,
        (_, 2) => Purchase::Panels,
        _ => Purchase::Drill,
    };
    let holding = game.answers().holding(at)?;
    let price = holding.prices.iter().find(|(known, _)| *known == what)?.1;
    Some(dear(price, "ore", state.stores.get(&holding.realm.base?)?.ore))
}

fn far() -> Words {
    Words::new("Too far", "A unit walks through your land, then one step out.")
}

/// Who beside this tile keeps a unit of this rank out: R-GRD-01.
fn guarded(state: &State, at: TileId, rank: Rank) -> Option<Words> {
    let side = state.tiles[at].side.filter(|side| *side != PLAYER)?;
    let guards = neighbours(state.n, at).iter().filter_map(|&near| Some((guard(state, near, side)?, near)));
    let (strong, near) = guards.max_by_key(|(strong, _)| *strong).filter(|(strong, _)| *strong >= rank)?;
    let by = match state.tiles[near].cover {
        Cover::Tower if strong == Rank::One => "A tower".into(),
        Cover::High if strong <= Rank::Two => "A high tower".into(),
        _ => format!("{}, rank {},", owner(side), strong as u8),
    };
    let need = needs(state, at, PLAYER).filter(|rank| has_rank(state, *rank));
    let need = need.map_or(String::new(), |rank| format!(" Needs rank {}.", rank as u8));
    Some(Words::new("Guarded", format!("{by} stands beside it.{need}")))
}

/// What a tap on this tile is told, and whether that stays until the next tap. `from`: the own unit that was
/// to go there. `holds`: the tap has chosen something, and that speaks for itself.
pub(crate) fn tapped(game: &Match, from: Option<TileId>, at: TileId, holds: bool) -> Option<(Words, bool)> {
    let state = game.state();
    if let Some((from, unit)) = from.and_then(|from| Some((from, state.tiles[from].unit?)))
        && state.tiles[at].land
    {
        let mut strong = state.clone();
        strong.tiles[from].unit = Some(Unit { rank: Rank::Three, ..unit });
        let near = reach(&strong, from).contains(&at);
        if near && let Some(words) = guarded(state, at, unit.rank) {
            return Some((words, false));
        }
        if !near && !holds {
            return Some((far(), false));
        }
    }
    (!holds).then(|| (about(state, at), state.tiles[at].side.is_some()))
}

/// What wins, in real numbers.
fn goal(game: &Match) -> Words {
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
    all.push(Words::new("Yellow wins next turn", "Take more land than he can take back."));
    all.push(Words::new("Yellow is cut in two", "1 ore more for him. Good if his units starve there."));
    all.push(Words::new("Yellow lost his base", "Good: some of his ore is yours. He founds a new one."));
    all.push(Words::new("Your land is cut", CUT));
    all.extend(
        [Loss::Units, Loss::Land, Loss::Bases].into_iter().flat_map(|loss| [lost(loss, 1), lost(loss, 12)]),
    );
    // Yellow has tile 41, and something that guards it on 42.
    state.learnt[Side::Yellow as usize] = vec![Skill::Guard];
    for at in [HERE, 42] {
        state.tiles[at] = Tile { side: Some(Side::Yellow), ..state.tiles[at] };
    }
    for cover in [Cover::Tower, Cover::High] {
        state.tiles[42].cover = cover;
        all.extend(guarded(&state, HERE, Rank::One));
    }
    state.tiles[42].cover = Cover::Empty;
    state.tiles[42].unit = Some(Unit { side: Side::Yellow, rank: Rank::Two, born: 0, acted: false });
    all.extend(guarded(&state, HERE, Rank::One));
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
    let wide = if height > width { 190 } else { 178 };
    let [mut x, mut y, mut at] = [4, 4, 0];
    for words in all() {
        // The first time only to learn how high it is.
        let high = draw(&mut Picture::new(0, 0, Tone::Glacier), [x, y, wide], &words);
        if y + high > height {
            (x, y) = (x + wide + 4, 4);
        }
        if x + wide > width {
            (x, y, at) = (4, 4, at + 1);
        }
        if at == page as i32 {
            draw(picture, [x, y, wide], &words);
        }
        y += high + 3;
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
    use rules::{Say, legal, planets};

    use super::*;
    use crate::play::stage::{Room, Stage};
    use crate::{Game, Screen};

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    #[test]
    fn every_text_fits() {
        // The last word of each moment can stand here, without a name: that leaves one more row.
        let last = |says: &[Say]| {
            let guide: Vec<_> = says.iter().filter(|say| say.who.is_guide()).collect();
            let ends = guide.chunk_by(|a, b| a.moment == b.moment).filter_map(|says| says.last());
            let ends = ends.filter(|say| !["win", "loss"].contains(&say.moment.as_str()));
            ends.map(|say| Words::new("", &say.words)).collect::<Vec<_>>()
        };
        let texts: Vec<Words> = planets().iter().flat_map(|planet| last(&planet.says)).chain(all()).collect();
        for (width, height, most) in [(780, 1688, 2), (1440, 900, 3)] {
            let zones = Zones::new(&Screen { width, height, ..PHONE });
            let room = place(&zones)[2] - 2 * MARGIN;
            let long = |Words { name, text }: &&Words| {
                text::width(name, false) > room || text::rows(text, room) > most + i32::from(name.is_empty())
            };
            assert_eq!(texts.iter().filter(long).collect::<Vec<_>>(), Vec::<&Words>::new());
        }
    }

    /// As a match opens, and with his base brought into sight.
    #[test]
    fn it_leaves_the_base_of_a_rival_free() {
        let low = [(1170, 1490, 2.), (1640, 2360, 2.), (1536, 2048, 2.)];
        for (width, height, density) in [(1440, 900, 1.), (1100, 800, 1.)].into_iter().chain(low) {
            let zones = Zones::new(&Screen { width, height, density, covered: [0.; 4] });
            for planet in planets().iter().filter(|planet| [3, 4].contains(&planet.first.n)) {
                let state = &planet.first;
                let base = |at: &TileId| {
                    state.tiles[*at].cover == Cover::Base && state.tiles[*at].side != Some(PLAYER)
                };
                for rival in (0..state.tiles.len()).filter(base) {
                    let mut stage = Stage::new(state);
                    stage.step(0., Room::of(&zones), true);
                    if state.n == 4 {
                        stage.turn_to(rival);
                        stage.step(0., Room::of(&zones), true);
                        stage.step(0., Room::of(&zones), true);
                    }
                    let his = |spot| stage.under(spot).is_some_and(|tap| tap.tile == Some(rival));
                    let seen = |spot| usize::from(his(spot)) * HIS_BASE;
                    let sky = [112, zones.width - if state.n == 4 { 51 } else { 20 }];
                    for words in all() {
                        let hidden = hides(clear(&zones, sky, &seen, &words), &seen, &words);
                        assert!(hidden <= ROOF, "{} on {width} x {height}: {words:?}", planet.id);
                    }
                }
            }
        }
    }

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
        assert_eq!(guarded(state, 35, Rank::One).unwrap().text, "A tower stands beside it. Needs rank 2.");
        assert_eq!(guarded(state, 35, Rank::Two), None);
        // What the tap has chosen speaks for itself.
        assert_eq!(tapped(&game, None, 87, true), None);
    }

    #[test]
    fn a_column_that_refuses_says_what_is_missing() {
        let game = table();
        let hand = |chosen| Hand { chosen: Some(chosen), ..Hand::default() };
        let text = |chosen, place| refused(&game, &hand(chosen), place).unwrap().text;
        assert_eq!(text(Chosen::Tile(40), 1), "Costs 4 ore, you have 1.");
        assert_eq!(text(Chosen::Unit(63), 2), "Costs 2 ore, you have 1.");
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
                for Words { name, text } in told {
                    for (word, from) in NEW {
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
