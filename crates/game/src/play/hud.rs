//! The edges of the screen during a turn: columns, store, goal.
//! What can be done stands up, what cannot is sunk and dark, what waits for a tap burns.

use kit::bar::{self, Land};
use kit::column::{self, Column, Piece, State as Look, Tag, finger, signed};
use kit::sprite::{Paint, Sheet, Sprite};
use kit::store::{Stock, store};
use kit::{Picture, Tone, motion};
use rules::{
    Command, Cover, DRILL_EATS, Event, Goal, Level, Purchase, Rank, Refusal, Side, State, Store, TileId,
    apply, campaign, drill_gives, forecast, income, learnable,
};

use super::hand::{Hand, sells};
use super::lost::{self, Loss};
use super::{Play, skills};
use crate::match_::{Match, PLAYER, knows};
use crate::scenes::Scene;
use crate::{Control, Input, Screen};

/// Where things stand: `docs/interface.md`, "Zones". In pixels of the picture.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Zones {
    pub width: i32,
    pub height: i32,
    pub upright: bool,
    /// The size of letters and signs.
    pub big: bool,
    /// What the device covers.
    pub top: i32,
    pub bottom: i32,
    /// Points of the system for each pixel.
    pub points: f32,
    scale: f32,
    /// Screen pixels of the picture above the upper edge of the screen.
    above: f32,
}

impl Zones {
    pub fn new(screen: &Screen) -> Self {
        let scale = screen.scale();
        let points = scale as f32 / screen.density;
        let (width, height) = (screen.width.div_ceil(scale), screen.height.div_ceil(scale));
        let upright = height > width;
        let covered = |points_covered: f32| (points_covered / points).ceil() as i32;
        Self {
            width: width as i32,
            height: height as i32,
            upright,
            big: upright && points < 2.0,
            top: covered(screen.covered[0]),
            bottom: covered(screen.covered[2]),
            points,
            scale: scale as f32,
            above: (height * scale - screen.height) as f32,
        }
    }

    /// Upright, but too low for what stands one below the other on a phone.
    pub fn low(&self) -> bool {
        self.upright && self.height - self.top - self.bottom < 430
    }

    /// The pixel of the picture under a place on the screen.
    pub fn pixel(&self, x: f32, y: f32) -> (i32, i32) {
        ((x / self.scale).floor() as i32, ((y + self.above) / self.scale).floor() as i32)
    }

    /// Undo, the places 1 to 3, End.
    fn column(&self, place: usize) -> i32 {
        let first = if self.upright { (self.width - 156 + 1) / 2 } else { 64 };
        match place {
            0 => 0,
            4 => self.width - column::WIDTH,
            _ => first + (place as i32 - 1) * column::WIDTH,
        }
    }

    /// A picture of this height without a pixel, for what only asks where a part stands.
    pub(super) fn floor(&self) -> Picture {
        Picture::new(0, self.height as usize, Tone::Glacier)
    }

    fn goal(&self) -> i32 {
        self.top + 4
    }

    fn store(&self) -> i32 {
        if self.upright { self.top + 30 } else { 7 }
    }

    pub fn sign(&self, name: &str) -> &'static Sprite {
        sprite(if self.big { Sheet::SignsBig } else { Sheet::Signs }, name)
    }
}

pub(super) fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

fn small(name: &str) -> Piece {
    Piece::sign(sprite(Sheet::Signs, name))
}

/// What the player has in hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    Unit(TileId),
    /// An own base, or an own tile without a unit.
    Tile(TileId),
}

/// What the middle place is for as long as nothing is chosen, in a level with skills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// The way to the skills.
    Open,
    /// The skills are on the screen, so no column is.
    Taken,
}

/// The moment that is shown.
#[derive(Clone, Copy)]
pub(crate) struct View<'a> {
    pub game: &'a Match,
    pub chosen: Option<Chosen>,
    /// The column in hand while its tile is still looked for.
    pub buying: Option<Purchase>,
    pub way: Way,
}

/// What a tap on the edges asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Press {
    Undo,
    End,
    Pause,
    /// To the next thing that is still ready.
    Go(TileId),
    Buy(Purchase),
    /// The unit there gets its move back.
    Again(TileId),
    /// To what was lost.
    Look(Loss),
    Skills,
}

/// Whose a touch is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Touch {
    /// It has nothing to do with the edges.
    Past,
    /// The edges have it, there is nothing to do.
    Held,
    Tap(Press),
}

/// A column that is wanted, and what a tap on it does.
#[derive(Clone)]
struct Stand {
    column: Column,
    height: i32,
    name: &'static str,
    /// None: it is too dear, or there is nothing to undo.
    press: Option<Press>,
    /// A tap on its front.
    front: Option<Press>,
}

impl View<'_> {
    fn own_turn(&self) -> bool {
        self.game.state().side == PLAYER && self.game.state().winner.is_none()
    }

    fn allows(&self, what: Purchase) -> bool {
        knows(self.game.state(), what)
    }

    /// Energy is taught with the first thing that gives or takes it.
    fn knows_energy(&self) -> bool {
        self.allows(Purchase::Panels) || self.allows(Purchase::Drill)
    }

    /// The base of the chosen realm, or of the only one.
    fn base(&self) -> Option<TileId> {
        let answers = self.game.answers();
        let realm = match (self.chosen, &answers.realms[..]) {
            (Some(Chosen::Unit(at) | Chosen::Tile(at)), _) => answers.holding(at)?,
            (None, [only]) => only,
            (None, _) if self.way == Way::Taken => answers.holding(skills::payer(self.game)?.0)?,
            (None, _) => return None,
        };
        realm.realm.base
    }

    /// Its store: now, and what the next turn brings.
    fn stock(&self) -> Option<(Store, Store)> {
        let (answers, base) = (self.game.answers(), self.base()?);
        let now = *self.game.state().stores.get(&base)?;
        let mut next = *answers.forecast.state.stores.get(&base)?;
        next -= now;
        Some((now, next))
    }

    /// For a unit that is done: the energy that its move costs once more, or what is missing.
    fn again(&self, zones: &Zones, at: TileId) -> Option<Stand> {
        let state = self.game.state();
        let all = |state: &State| state.stores.values().map(|store| store.energy).sum::<i32>();
        let (dear, dark, text) = match apply(state, Command::Again(at)) {
            Ok((next, _)) => {
                let dark = forecast(&next).events.iter().any(|event| matches!(event, Event::Dark { .. }));
                (false, dark, (all(state) - all(&next)).to_string())
            }
            Err(Refusal::LacksEnergy { price, .. }) => (true, false, price.to_string()),
            Err(_) => return None,
        };
        let sign = small(if dark { "energy-out" } else { "energy" });
        Some(Stand {
            column: Column {
                sign: Some(sprite(Sheet::SignsBig, "twice")),
                state: if dear { Look::Dark } else { Look::Ready },
                tag: Some(Tag { price: vec![sign, Piece::text(text)], change: Vec::new() }),
                ..plain(zones)
            },
            height: if dear { column::down } else { column::up }(zones.big, zones.bottom),
            name: "Move again",
            press: (!dear).then_some(Press::Again(at)),
            front: None,
        })
    }

    /// A thing in this realm: on ice what it costs, or what is missing. `later`: not before the unit may move.
    fn purchase(&self, zones: &Zones, what: Purchase, at: TileId, later: bool) -> Option<Stand> {
        let holding = self.game.answers().holding(at)?;
        let price = holding.prices.iter().find(|(known, _)| *known == what)?.1;
        let (now, next) = self.stock()?;
        let (sheet, picture, name) = match what {
            Purchase::Unit => (Sheet::Units, "unit-1", "Unit"),
            Purchase::Rank2 => (Sheet::Units, "unit-2", "Rank up"),
            Purchase::Rank3 => (Sheet::Units, "unit-3", "Rank up"),
            Purchase::Panels => (Sheet::Tiles, "panels", "Panels"),
            Purchase::Drill => (Sheet::Tiles, "drill", "Drill"),
            Purchase::Tower => (Sheet::Figures, "tower", "Tower"),
            Purchase::High => (Sheet::Figures, "high-tower", "High tower"),
        };
        let missing = now.ore < price && !later;
        let dear = missing || later;
        let mut tag = Tag { price: vec![small("ore")], change: Vec::new() };
        // Always the price: the ore that is missing, with its minus, was read as a discount.
        tag.price.push(Piece::text(price.to_string()));
        if matches!(what, Purchase::Rank2 | Purchase::Rank3) && !later {
            // The unit is done after it: its stone of light is out.
            tag.price.push(small("spent"));
        }
        let change = change(self.game.state(), what);
        if change.ore != 0 {
            tag.change = vec![Piece::text(signed(change.ore)), small("ore-small").after(1)];
        }
        if change.energy != 0 && self.knows_energy() {
            let (before, between) = if change.ore == 0 { (3, 2) } else { (4, 1) };
            let short = now.energy + next.energy + change.energy < 0;
            let sign = small(if short { "energy-out" } else { "energy" });
            tag.change.extend([Piece::text(signed(change.energy)).after(before), sign.after(between)]);
        }
        Some(Stand {
            column: Column {
                state: if dear { Look::Dark } else { Look::Ready },
                chosen: self.buying == Some(what),
                tag: Some(tag),
                ..Column::new(sprite(sheet, picture), zones.big)
            },
            height: if dear { column::down } else { column::up }(zones.big, zones.bottom),
            name,
            press: (!dear).then_some(Press::Buy(what)),
            front: None,
        })
    }

    /// What the rival took, until a purchase or an own action wants the place.
    fn loss(&self, zones: &Zones, loss: Loss) -> Option<Stand> {
        let count = loss.tiles(lost::open(self.game)?).len();
        // Rubble and a number, as it lies on the planet: a minus alone was read as a price.
        let (sheet, picture, name, rubble) = match loss {
            Loss::Units => (Sheet::Units, "unit-1", "Unit lost", true),
            Loss::Land => (Sheet::Tiles, "plain", "Land lost", true),
            Loss::Bases => (Sheet::Tiles, "base", "Base moved", false),
        };
        let mut price = if rubble { vec![small("rubble")] } else { Vec::new() };
        price.push(Piece::text(count.to_string()));
        // Bare land has no picture of its own: the rubble lies on it, as on the planet.
        let sign = (loss == Loss::Land).then(|| sprite(Sheet::SignsBig, "rubble"));
        (count > 0).then(|| Stand {
            column: Column {
                state: Look::Lost,
                sign,
                tag: Some(Tag { price, change: Vec::new() }),
                ..Column::new(sprite(sheet, picture), zones.big)
            },
            height: column::up(zones.big, zones.bottom),
            name,
            press: Some(Press::Look(loss)),
            front: None,
        })
    }

    /// What the chosen tile sells, or rank up in 2 for a unit: a thing keeps its place for ever.
    fn purchases(&self, zones: &Zones) -> [Option<Stand>; 3] {
        let state = self.game.state();
        match self.chosen {
            Some(Chosen::Unit(at)) => {
                let unit = state.tiles[at].unit.filter(|unit| unit.side == PLAYER);
                let done = unit.is_some_and(|unit| unit.acted);
                let again = if done { self.again(zones, at) } else { None };
                if done && again.is_none() {
                    return [None, None, None];
                }
                let what = match unit.map(|unit| unit.rank) {
                    Some(Rank::One) => Purchase::Rank2,
                    Some(Rank::Two) => Purchase::Rank3,
                    _ => return [again, None, None],
                };
                [again, self.purchase(zones, what, at, done), None]
            }
            Some(Chosen::Tile(at)) if state.tiles[at].side == Some(PLAYER) => {
                sells(state.tiles[at].cover).map(|what| self.purchase(zones, what?, at, false))
            }
            _ => [None, None, None],
        }
    }

    fn undo(&self, zones: &Zones) -> Stand {
        let can = self.game.can_undo();
        Stand {
            column: Column {
                sign: Some(sprite(Sheet::SignsBig, "undo")),
                state: if can { Look::Ready } else { Look::Dark },
                ..plain(zones)
            },
            height: if can { column::up } else { column::down }(zones.big, zones.bottom),
            name: "Undo",
            press: can.then_some(Press::Undo),
            front: None,
        }
    }

    /// Rises while units are done, burns when nothing is left or the goal is met.
    fn end(&self, zones: &Zones) -> Stand {
        let answers = self.game.answers();
        let useful = &answers.useful;
        let (down, up) = (column::down(zones.big, zones.bottom), column::up(zones.big, zones.bottom));
        let left = useful.units.len() as i32;
        let wins = answers.forecast.wins;
        let nothing = left == 0 && useful.bases.is_empty() && useful.land.is_empty();
        let units = self.game.state().tiles.iter().filter_map(|tile| tile.unit);
        let all = units.filter(|unit| unit.side == PLAYER).count() as i32;
        let height = match () {
            () if wins => up + 10,
            () if nothing => up,
            () if all == 0 => down,
            () => down + (98 * (all - left) + 5 * all) / (10 * all),
        };
        let price = match () {
            () if wins => vec![Piece::text("Win")],
            () if !answers.dark.is_empty() && self.knows_energy() => {
                vec![Piece::sign(zones.sign("energy-out"))]
            }
            () if left > 0 => vec![Piece::text(left.to_string()), small("ready")],
            () if !nothing => vec![small("ore")],
            () => Vec::new(),
        };
        let burns = wins || nothing;
        Stand {
            column: Column {
                sign: Some(sprite(Sheet::SignsBig, "end")),
                ring: burns,
                tag: (!price.is_empty()).then_some(Tag { price, change: Vec::new() }),
                ..plain(zones)
            },
            height,
            name: "End turn",
            press: Some(Press::End),
            front: if burns { None } else { self.next_ready().map(Press::Go) },
        }
    }

    /// The unit after the chosen one that can still act, a base that can sell, or land to build on.
    fn next_ready(&self) -> Option<TileId> {
        let useful = &self.game.answers().useful;
        let lists = [&useful.units, &useful.bases, &useful.land];
        let list = lists.into_iter().find(|list| !list.is_empty())?;
        let after = match self.chosen {
            Some(Chosen::Unit(at) | Chosen::Tile(at)) => list.iter().find(|&&ready| ready > at),
            None => None,
        };
        after.or(list.first()).copied()
    }

    /// The prices and changes on the columns.
    #[cfg(test)]
    pub fn tags(&self, zones: &Zones) -> Vec<Tag> {
        self.stands(zones).into_iter().flatten().filter_map(|stand| stand.column.tag).collect()
    }

    /// The way to the skills, with the price of the cheapest. Nothing to pay with does not close it.
    fn skills(&self, zones: &Zones) -> Option<Stand> {
        let price = skills::price(self.game, skills::cheapest(self.game)?);
        let (_, ore) = skills::payer(self.game)?;
        let dear = ore < price;
        let text = price.to_string();
        Some(Stand {
            column: Column {
                sign: Some(sprite(Sheet::SignsBig, "skills")),
                state: if dear { Look::Waits } else { Look::Ready },
                tag: Some(Tag { price: vec![small("ore"), Piece::text(text)], change: Vec::new() }),
                ..plain(zones)
            },
            height: if dear { column::down } else { column::up }(zones.big, zones.bottom),
            name: "Skills",
            press: Some(Press::Skills),
            front: None,
        })
    }

    fn stands(&self, zones: &Zones) -> [Option<Stand>; 5] {
        if !self.own_turn() || self.way == Way::Taken {
            return [const { None }; 5];
        }
        let [one, two, three] = match self.chosen {
            Some(_) => self.purchases(zones),
            None => {
                let [one, two, three] = Loss::ALL.map(|loss| self.loss(zones, loss));
                [one, two.or(self.skills(zones)), three]
            }
        };
        [Some(self.undo(zones)), one, two, three, Some(self.end(zones))]
    }

    /// `calls`: a rival who will win if nobody stops him. His stones stand up, and his turns are lit.
    fn draw_goal(&self, picture: &mut Picture, zones: &Zones, calls: Option<Side>) {
        let state = self.game.state();
        let answers = self.game.answers();
        let (middle, y) = ((zones.width + 1) / 2, zones.goal());
        let plates = |picture: &mut Picture, name, wanted, comes| {
            bar::income(picture, middle, y, sprite(Sheet::Signs, name), wanted, comes);
        };
        match state.goal {
            Goal::Land { percent, turns } => {
                let tiles = state.tiles.iter().filter(|tile| tile.land).count() as i32;
                let own = |&side| {
                    let own = state.tiles.iter().filter(|tile| tile.side == Some(side)).count();
                    (side as u8, own as i32)
                };
                let sides: Vec<(u8, i32)> = state.sides.iter().map(own).collect();
                // Who has all but the rival's land wins without the rest: it is about him.
                let hunts = percent == 100 && sides.iter().skip(1).any(|(_, own)| *own > 0);
                // On the own turn this turn counts already: what is lit is what End would leave.
                let held = if self.own_turn() { &answers.forecast.state } else { state };
                let land = Land {
                    tiles,
                    sides: &sides,
                    turn: calls.unwrap_or(state.side) as u8,
                    goal: Some((percent as i32 * tiles + 99) / 100),
                    hunts,
                    turns: if turns > 1 { turns as i32 } else { 0 },
                    held: held.streak[calls.unwrap_or(PLAYER) as usize] as i32,
                };
                land.draw(picture, middle, y, (zones.width - 24).min(217));
            }
            Goal::Ore(wanted) => plates(picture, "ore", wanted, self.comes().ore),
            Goal::Energy(wanted) => plates(picture, "energy", wanted, self.comes().energy),
        }
    }

    /// What the next end of the player's turn brings to all realms together.
    pub(super) fn comes(&self) -> Store {
        let state = self.game.state();
        let sum = |events: &[Event]| {
            let mut all = Store::default();
            for event in events {
                if let Event::Income { change, .. } = event {
                    all += *change;
                }
            }
            all
        };
        if state.side == PLAYER {
            return sum(&self.game.answers().forecast.events);
        }
        sum(&forecast(&State { side: PLAYER, ..state.clone() }).events)
    }

    /// What the level has taught of the store: spoken names and numbers.
    /// `comes`: ore that is still on its way to a base.
    fn stocks(&self, zones: &Zones, comes: Option<(TileId, i32)>) -> Vec<(&'static str, Stock)> {
        let Some((now, next)) = self.stock().filter(|_| self.own_turn()) else { return Vec::new() };
        let ore = Stock { sign: zones.sign("ore"), broken: None, now: now.ore, next: next.ore };
        let energy = Stock {
            sign: zones.sign("energy"),
            broken: Some(zones.sign("energy-out")),
            now: now.energy,
            next: next.energy,
        };
        let climbs = comes.filter(|(base, _)| self.base() == Some(*base)).map_or(0, |(_, ore)| ore);
        let ore = Stock { now: ore.now - climbs, ..ore };
        let mut stocks = Vec::new();
        let state = self.game.state();
        if !state.allow.is_empty() || !learnable(state, PLAYER).is_empty() {
            stocks.push(("Ore", ore));
        }
        if self.knows_energy() {
            stocks.push(("Energy", energy));
        }
        stocks
    }
}

/// Draws the store and gives its place.
fn draw_store(picture: &mut Picture, zones: &Zones, stocks: &[(&str, Stock)]) -> column::Place {
    let stocks: Vec<Stock> = stocks.iter().map(|(_, stock)| *stock).collect();
    store(picture, 10, zones.store(), zones.big, &stocks)
}

fn plain(zones: &Zones) -> Column {
    Column::new(sprite(Sheet::Tiles, "plain"), zones.big)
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

/// Low enough that nothing of a column is seen.
const AWAY: i32 = -50;

/// How a column gets from where it stood to where it is wanted.
#[derive(Clone)]
struct Slot {
    /// What stands there, or did until it sank.
    stand: Option<Stand>,
    from: i32,
    to: i32,
    ms: f64,
    /// Milliseconds since it was to burn.
    burns: Option<f64>,
}

impl Slot {
    fn height(&self) -> i32 {
        if self.to > self.from {
            self.from + motion::rise(self.ms, self.to - self.from)
        } else {
            self.to + motion::sink(self.ms, self.from - self.to)
        }
    }

    /// The light, and whether the ring is there: End rises, then light climbs, then the ring.
    fn light(&self) -> (i32, bool) {
        self.burns.map_or((0, false), |ms| (motion::climb(ms - 160.0, self.to), ms >= 560.0))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Column { place: usize, front: bool },
    Pause,
}

impl Spot {
    fn place(self) -> Option<usize> {
        if let Spot::Column { place, .. } = self { Some(place) } else { None }
    }
}

/// The columns as they move, and the finger on them.
pub(crate) struct Hud {
    slots: [Slot; 5],
    /// The finger that is down, where it went down, and whether it is still there.
    held: Option<(u32, Spot, bool)>,
    over: Option<Spot>,
    /// The rival whose stones stand up in the bar, though it is not his turn.
    pub calls: Option<Side>,
    /// Ore that is still on its way to a base.
    pub comes: Option<(TileId, i32)>,
    /// Columns that were let go or shake, and for how many milliseconds.
    released: Option<(usize, f64)>,
    shaken: Option<(usize, f64)>,
}

impl Hud {
    pub fn new() -> Self {
        let slot = Slot { stand: None, from: AWAY, to: AWAY, ms: 0.0, burns: None };
        Self {
            slots: std::array::from_fn(|_| slot.clone()),
            held: None,
            over: None,
            calls: None,
            comes: None,
            released: None,
            shaken: None,
        }
    }

    /// Goes on by some seconds. True while something moves.
    pub fn step(&mut self, view: &View, zones: &Zones, seconds: f64, still: bool) -> bool {
        let ms = seconds * 1000.0;
        let mut coming = 0.0;
        let mut moves = false;
        for (slot, wanted) in self.slots.iter_mut().zip(view.stands(zones)) {
            slot.ms += ms;
            let to = wanted.as_ref().map_or(AWAY, |stand| stand.height);
            if to != slot.to {
                let new = slot.stand.is_none();
                (slot.from, slot.to) = (slot.height(), to);
                slot.ms = if new { -coming } else { 0.0 };
                coming += if new { motion::RISE_NEXT } else { 0.0 };
            }
            let burns = wanted.as_ref().is_some_and(|stand| stand.column.ring);
            slot.burns = burns.then(|| slot.burns.map_or(0.0, |before| before + ms));
            if still {
                slot.from = slot.to;
                slot.burns = slot.burns.map(|_| f64::INFINITY);
            }
            let stands = slot.height() == slot.to;
            if wanted.is_some() || stands {
                slot.stand = wanted;
            }
            moves |= !stands || (burns && !slot.light().1);
        }
        for (movement, long) in [(&mut self.released, 60.0), (&mut self.shaken, 240.0)] {
            *movement = movement.map(|(place, before)| (place, before + ms)).filter(|(_, ms)| *ms < long);
            moves |= movement.is_some();
        }
        moves
    }

    /// The goal, the store and the pause sign.
    pub fn draw(&self, picture: &mut Picture, view: &View, zones: &Zones) {
        view.draw_goal(picture, zones, self.calls);
        draw_store(picture, zones, &view.stocks(zones, self.comes));
        if view.own_turn() {
            let [x, y, ..] = pause(zones);
            let ink = Paint { ink: Some(Tone::Night), ..Paint::default() };
            zones.sign("pause").draw(picture, x, y, ink);
        }
    }

    pub fn draw_columns(&self, picture: &mut Picture, zones: &Zones) {
        for (place, slot) in self.slots.iter().enumerate() {
            let Some(stand) = &slot.stand else { continue };
            let at = |movement: Option<(usize, f64)>| {
                movement.filter(|(moved, _)| *moved == place).map(|(_, ms)| ms)
            };
            let pressed = self.held.is_some_and(|(_, spot, on)| on && spot.place() == Some(place));
            let over = self.over.is_some_and(|spot| spot.place() == Some(place));
            let touch = match at(self.released) {
                _ if stand.press.is_none() => 0,
                _ if pressed => column::PRESSED,
                Some(ms) => motion::release(ms),
                None if over => column::OVER,
                None => 0,
            };
            let (light, ring) = slot.light();
            let x = zones.column(place) + at(self.shaken).map_or(0, motion::shake);
            Column { light, ring, ..stand.column.clone() }.draw(picture, x, slot.height() + touch);
        }
    }

    /// The column that has just refused a tap.
    pub fn refused(&self) -> Option<usize> {
        self.shaken.filter(|(_, ms)| *ms == 0.0).map(|(place, _)| place)
    }

    /// The purchase under the finger or the pointer, if it can be paid.
    pub fn pointed(&self) -> Option<Purchase> {
        if let Some(Press::Buy(what)) = self.pressed() { Some(what) } else { None }
    }

    /// What the column under the finger or the pointer would do.
    pub fn pressed(&self) -> Option<Press> {
        let held = self.held.map(|(_, spot, on)| on.then_some(spot));
        let place = held.unwrap_or(self.over)?.place()?;
        self.slots[place].stand.as_ref()?.press
    }

    /// Hands a touch in, before anything else gets it.
    pub fn touch(&mut self, view: &View, zones: &Zones, input: Input) -> Touch {
        let under = |x, y| spot(view, zones, zones.pixel(x, y));
        match input {
            Input::Press { id, x, y } => {
                self.over = None;
                let Some(spot) = under(x, y) else { return Touch::Past };
                self.held = self.held.or(Some((id, spot, true)));
                Touch::Held
            }
            Input::Move { id, x, y } => match &mut self.held {
                Some((finger, spot, on)) if *finger == id => {
                    *on = under(x, y) == Some(*spot);
                    Touch::Held
                }
                _ => Touch::Past,
            },
            Input::Release { id, x, y } => match self.held {
                Some((finger, spot, _)) if finger == id => {
                    self.held = None;
                    if under(x, y) == Some(spot) { self.tap(view, zones, spot) } else { Touch::Held }
                }
                _ => Touch::Past,
            },
            Input::Cancel { id } if self.held.is_some_and(|(finger, ..)| finger == id) => {
                self.held = None;
                Touch::Held
            }
            Input::Hover { x, y } => {
                self.over = under(x, y);
                if self.over.is_some() { Touch::Held } else { Touch::Past }
            }
            _ => Touch::Past,
        }
    }

    fn tap(&mut self, view: &View, zones: &Zones, spot: Spot) -> Touch {
        let Spot::Column { place, front } = spot else { return Touch::Tap(Press::Pause) };
        let Some(stand) = &view.stands(zones)[place] else { return Touch::Held };
        match stand.press {
            Some(press) => {
                self.released = Some((place, 0.0));
                Touch::Tap(stand.front.filter(|_| front).unwrap_or(press))
            }
            None => {
                // Undo has nothing to say when there is nothing to undo.
                self.shaken = (place != 0).then_some((place, 0.0));
                Touch::Held
            }
        }
    }

    pub fn controls(&self, view: &View, zones: &Zones) -> Vec<Control> {
        let columns = view.stands(zones).into_iter().enumerate().filter_map(|(place, stand)| {
            let stand = stand?;
            let place = column::place(&zones.floor(), zones.column(place), stand.height);
            Some(Control { name: stand.name.into(), place, on: stand.press.is_some() })
        });
        let mut controls: Vec<Control> = columns.collect();
        if view.own_turn() {
            let place = finger(pause(zones), zones.points);
            controls.push(Control { name: "Pause".into(), place, on: true });
        }
        let stocks = view.stocks(zones, self.comes);
        let mut left = 10;
        for (i, (name, Stock { now, next, .. })) in stocks.iter().enumerate() {
            let [x, y, width, height] = draw_store(&mut zones.floor(), zones, &stocks[..=i]);
            let place = [left, y, x + width - left, height];
            controls.push(Control { name: format!("{name} {now} {}", signed(*next)), place, on: false });
            left = x + width;
        }
        controls
    }
}

/// Where the pause sign stands.
fn pause(zones: &Zones) -> column::Place {
    let sign = zones.sign("pause");
    let y = zones.store() + if zones.big { 0 } else { 1 };
    [zones.width - 10 - sign.width, y, sign.width, sign.height]
}

/// What lies there, by where the columns are wanted and not where they are on their way.
fn spot(view: &View, zones: &Zones, (x, y): (i32, i32)) -> Option<Spot> {
    let inside = |[left, top, width, height]: column::Place| {
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    };
    for (place, stand) in view.stands(zones).into_iter().enumerate() {
        let Some(stand) = stand else { continue };
        let left = zones.column(place);
        if inside(column::place(&zones.floor(), left, stand.height)) {
            let front = stand.front.is_some() && inside(column::front(&zones.floor(), left, stand.height));
            return Some(Spot::Column { place, front });
        }
    }
    (view.own_turn() && inside(finger(pause(zones), zones.points))).then_some(Spot::Pause)
}

/// The states of the pictures in `docs/interface`, on a planet of their own.
/// `bought`: panels that were bought there just now, so there is something to undo.
fn game(state: &str, bought: Option<TileId>) -> Match {
    let level = campaign().swap_remove(10);
    let first = format!("planet 3\nland 2 3 5-9 15 34-43 66 68 73 87 88\n{state}");
    let first = first.parse().expect("a scene has a state that can be read");
    let mut game = Match::start(&Level { first, ..level });
    if let Some(at) = bought {
        game.send(Command::Panels(at)).expect("a scene buys what it can pay");
    }
    game
}

/// Red with three units, one of them done, against blue. `store` is that of red.
fn red_and_blue(store: &str, units: &str, more: &str) -> String {
    format!(
        "sides red blue\nred 6 8 37 38 40-42\nblue 15 34 35 68\nbase 34 40\ndrill 37\npanels 6\n\
         store 40 {store}\n{units}\nblue rank1 35\n{more}"
    )
}

pub(crate) const SCENES: &[Scene] = &[
    // The land gives just what the units eat, and the tile of a tower gives nothing any more.
    ("dark", || {
        let units = "red rank1 37\nred rank2 8 38! 41! 42";
        let more = "red 39\nallow unit rank2 rank3 panels drill tower high";
        let state = red_and_blue("9 0", units, more).replace("drill 37\n", "");
        let hand = Hand { chosen: Some(Chosen::Tile(39)), buying: Some(Purchase::Tower), ..Hand::default() };
        Box::new(Play::holding(game(&state, None), hand))
    }),
    ("goal", || {
        let state = "sides red blue\nred 2 3 5 6 8 36-42 66 87\nblue 15 34 35\nbase 34 40\ndrill 37\npanels 6\n\
                     store 40 6 9\nstreak 2 0 0 0\nred rank1 8! 41! 66!\nred rank2 42!";
        Box::new(Play::scene(game(state, Some(38))))
    }),
];

#[cfg(test)]
mod tests {
    use super::*;

    const READY: &str = "red rank1 8 41!\nred rank2 42";
    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    fn scene(name: &str) -> crate::Game {
        let mut game = crate::Game::scene(name).unwrap();
        game.input(Input::Still(true));
        game.input(Input::Screen(PHONE));
        game.frame(0.0);
        game
    }

    fn tap(hud: &mut Hud, view: &View, (x, y): (i32, i32)) -> Touch {
        let zones = Zones::new(&PHONE);
        let (x, y) = (x as f32 * zones.scale + 1.0, y as f32 * zones.scale - zones.above + 1.0);
        assert_eq!(hud.touch(view, &zones, Input::Press { id: 1, x, y }), Touch::Held);
        hud.touch(view, &zones, Input::Release { id: 1, x, y })
    }

    #[test]
    fn a_column_that_is_too_dear_shakes_and_does_nothing_else() {
        let mut game = scene("dear");
        let (before, controls) = (game.picture().clone(), game.controls());
        let unit = controls.iter().find(|control| control.name == "Unit").unwrap();
        assert!(!unit.on);
        let [x, y, ..] = unit.place.map(|pixels| (pixels * 3 + 30) as f32);
        game.input(Input::Press { id: 1, x, y });
        game.frame(0.02);
        assert_eq!(*game.picture(), before);
        game.input(Input::Release { id: 1, x, y });
        assert!(game.frame(0.02).next.is_some());
        assert_ne!(*game.picture(), before);
        // The line has said why.
        game.frame(3.0);
        assert_eq!(*game.picture(), before);
        assert_eq!(game.controls(), controls);
    }

    #[test]
    fn a_tap_says_what_it_asks_for() {
        let more = "red 39\ntower 6\nallow unit rank2 rank3 panels drill tower high";
        let game = game(&red_and_blue("12 7", READY, more).replace("panels 6\n", ""), Some(38));
        let view = |chosen| View { game: &game, chosen, buying: None, way: Way::Open };
        let (view, land, tower) =
            (view(Some(Chosen::Tile(40))), view(Some(Chosen::Tile(39))), view(Some(Chosen::Tile(6))));
        let hud = &mut Hud::new();
        for (view, place, press) in [
            (&view, (10, 520), Press::Undo),
            (&view, (60, 520), Press::Buy(Purchase::Unit)),
            (&land, (60, 520), Press::Buy(Purchase::Tower)),
            (&land, (120, 520), Press::Buy(Purchase::Panels)),
            (&land, (170, 520), Press::Buy(Purchase::Drill)),
            (&tower, (60, 520), Press::Buy(Purchase::High)),
            (&view, (230, 470), Press::End),
            (&view, (230, 520), Press::Go(42)),
            (&view, (230, 70), Press::Pause),
        ] {
            assert_eq!(tap(hud, view, place), Touch::Tap(press), "{place:?}");
        }
        for (view, count) in [(&view, 3), (&land, 5), (&tower, 3)] {
            assert_eq!(view.stands(&Zones::new(&PHONE)).iter().flatten().count(), count);
        }
        let zones = Zones::new(&PHONE);
        assert_eq!(hud.touch(&view, &zones, Input::Press { id: 1, x: 390.0, y: 800.0 }), Touch::Past);
    }

    #[test]
    fn what_a_level_does_not_allow_does_not_exist() {
        let levels = campaign();
        let names = |level: usize, chosen: fn(&Match) -> Chosen| {
            let game = Match::start(&levels[level - 1]);
            let view = View { game: &game, chosen: Some(chosen(&game)), buying: None, way: Way::Open };
            let controls = Hud::new().controls(&view, &Zones::new(&PHONE));
            let first = |control: Control| control.name.split(' ').next().unwrap().to_owned();
            controls.into_iter().map(first).collect::<Vec<_>>()
        };
        let base = |game: &Match| Chosen::Tile(game.answers().realms[0].realm.base.unwrap());
        let unit = |game: &Match| Chosen::Unit(game.answers().useful.units[0]);
        assert_eq!(names(1, unit), ["Undo", "End", "Pause"]);
        assert_eq!(names(2, base), ["Undo", "Unit", "End", "Pause", "Ore"]);
        assert_eq!(names(4, unit), ["Undo", "Rank", "End", "Pause", "Ore"]);
        let land = |game: &Match| {
            let bare = |at: &TileId| {
                let tile = game.state().tiles[*at];
                tile.side == Some(PLAYER) && tile.cover == Cover::Empty && tile.unit.is_none()
            };
            Chosen::Tile((0..).find(bare).unwrap())
        };
        assert_eq!(names(5, base), ["Undo", "End", "Pause", "Ore", "Energy"]);
        assert_eq!(names(6, base), ["Undo", "Unit", "End", "Pause", "Ore", "Energy"]);
        assert_eq!(names(6, land), ["Undo", "Panels", "Drill", "End", "Pause", "Ore", "Energy"]);
    }

    #[test]
    fn end_rises_then_light_climbs_then_the_ring() {
        let game = game(&red_and_blue("2 7", "red rank1 8! 41!\nred rank2 42!", ""), Some(38));
        let view = View { game: &game, chosen: None, buying: None, way: Way::Open };
        let (mut hud, zones) = (Hud::new(), Zones::new(&PHONE));
        let mut seen = Vec::new();
        for _ in 0..3 {
            let moves = hud.step(&view, &zones, 0.3, false);
            let (light, ring) = hud.slots[4].light();
            seen.push((moves, light, ring));
        }
        assert_eq!(seen, [(true, 0, false), (true, 28, false), (false, 80, true)]);
        assert_eq!(hud.slots[4].height(), 80);
    }
}
