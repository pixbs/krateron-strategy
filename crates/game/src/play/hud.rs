//! What stands on the screen during a turn: stock, goal and pause above, keys below.
//! A key is there only while it can be used. All in the hand of the player decides which ones.

use kit::bar::{self, Bar};
use kit::column::{Place, finger, signed};
use kit::key::{ALONE, Form, Key, State as Look, Touch as Held};
use kit::motion::Flaps;
use kit::plate::Told;
use kit::sprite::{Paint, Sheet, Sprite};
use kit::store::{Stock, store};
use kit::{Picture, Tone, motion, shape, text};
use rules::{
    BARTER, Command, Event, Goal, Level, Purchase, Rank, Refusal, Share, Side, Skill, State, Store, TileId,
    apply, campaign, forecast, learnable, share,
};

use super::hand::{Hand, sells};
use super::lesson::Leads;
use super::stage::Stage;
use super::{Play, skills};
use crate::match_::{Match, PLAYER, colour, knows_energy};
use crate::place::{Main, Places, Row, THINGS, places};
use crate::scenes::Scene;
use crate::words::{Named, named, word};
use crate::{Control, Input, Screen, controls};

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

    /// A picture of this height without a pixel, for what only asks where a part stands.
    pub(super) fn floor(&self) -> Picture {
        Picture::new(0, self.height as usize, Tone::Glacier)
    }

    fn store(&self) -> i32 {
        match () {
            () if !self.upright => 7,
            () if self.big => self.top + 9,
            () => self.top + 13,
        }
    }

    /// The star of Win, away from the end of the turn: in the middle above the planet, or at the left. Where that is
    /// low the planet fills the middle, and beside it there is room.
    fn win(&self) -> Place {
        match () {
            () if !self.upright => [20, 70, 84, 84],
            () if self.low() => [self.width - 74, (self.top + self.height) / 2 - 96, 68, 68],
            () => [self.width / 2 - 34, self.top + 30, 68, 68],
        }
    }

    pub fn sign(&self, name: &str) -> &'static Sprite {
        sprite(if self.big { Sheet::SignsBig } else { Sheet::Signs }, name)
    }
}

pub(super) fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

/// What the player has in hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    Unit(TileId),
    /// An own base, or an own tile without a unit.
    Tile(TileId),
}

/// Whether the keys have the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    Open,
    /// The skills or somebody who speaks are there, so no key is.
    Taken,
}

/// The moment that is shown.
#[derive(Clone, Copy)]
pub(crate) struct View<'a> {
    pub game: &'a Match,
    pub chosen: Option<Chosen>,
    /// The key in hand while its tile is still looked for.
    pub buying: Option<Purchase>,
    pub way: Way,
    /// The keys of this turn as they came, for each keeps its place until the turn ends.
    pub kept: [Option<Press>; MOST],
    /// Those that lead to the lesson are white.
    pub leads: Leads,
}

/// So many keys have a place in the row of a match, upright.
pub(crate) const MOST: usize = 6;
/// Milliseconds a key stands there before it takes a finger: who taps on through a talk, or taps twice, does not
/// press what he has not seen. For the keys that pay, end a turn or take one back it is twice that.
const SEEN: f64 = 300.0;

/// What a tap on a key asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Press {
    /// Lets go of what is chosen.
    Close,
    Undo,
    End,
    /// The goal is met, and that is enough.
    Win,
    Pause,
    /// The turn of a rival goes by faster.
    Faster,
    /// This is chosen: a unit that can act, a base that can buy, a tile to build on.
    Go(TileId),
    Buy(Purchase),
    /// The unit there gets its move back.
    Again(TileId),
    /// Energy of the base there becomes ore.
    Barter(TileId),
    Skills,
}

/// The tile of a key that is done, where it stood, and the milliseconds since then.
type Flies = (TileId, [i32; 2], f64);
/// So long it flies into the star of End turn.
const FLIGHT: f64 = 400.0;

/// Whose a touch is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Touch {
    /// It has nothing to do with the keys.
    Past,
    /// A key has it, there is nothing to do.
    Held,
    Tap(Press),
}

/// A key that is wanted, and what a tap on it does.
#[derive(Clone, Debug)]
struct Stand {
    sign: &'static str,
    word: String,
    form: Form,
    look: Look,
    /// For people who do not see it.
    name: &'static str,
    press: Press,
    /// It is done, only its place is left.
    gone: bool,
}

impl Stand {
    fn new(sign: &'static str, name: &'static str, press: Press) -> Self {
        Self { sign, word: name.into(), form: Form::Beside, look: Look::Ready, name, press, gone: false }
    }

    /// The main key.
    fn star(name: &'static str, press: Press) -> Self {
        Self { form: Form::Star, ..Self::new("", name, press) }
    }

    /// Its sign alone.
    fn thing(sign: &'static str, word: impl Into<String>, name: &'static str, press: Press) -> Self {
        Self { word: word.into(), form: Form::Thing, ..Self::new(sign, name, press) }
    }

    fn on(&self) -> bool {
        self.look != Look::Dear
    }
}

/// All keys of a moment: the main ones, the last of them at the right, and the row above them.
#[derive(Default)]
struct Keys {
    main: Vec<Stand>,
    win: Option<Stand>,
    row: Vec<Stand>,
}

impl Keys {
    fn places(&self, zones: &Zones, told: &Told) -> Places {
        let count = self.row.len() as i32;
        let row = match self.row.first().map(|stand| stand.form) {
            None => Row::None,
            Some(Form::Thing | Form::Holds(_)) => Row::Things(count),
            Some(_) => Row::Buys(count),
        };
        places(zones, Main::Match(self.main.len() as i32), row, told)
    }

    /// Each with its place, the main key first.
    fn laid(&self, zones: &Zones) -> Vec<(&Stand, Place)> {
        let places = self.places(zones, &Told::default());
        let main = self.main.iter().zip(places.main).rev();
        let win = self.win.iter().map(|stand| (stand, zones.win()));
        main.chain(win).chain(self.row.iter().zip(places.row)).collect()
    }
}

impl View<'_> {
    fn own_turn(&self) -> bool {
        self.game.state().side == PLAYER && self.runs()
    }

    fn runs(&self) -> bool {
        self.game.state().winner.is_none()
    }

    /// What is chosen on own land: only there is something to buy and a store.
    fn own(&self) -> Option<Chosen> {
        self.chosen.filter(|chosen| {
            let (Chosen::Unit(at) | Chosen::Tile(at)) = *chosen;
            self.game.state().tiles[at].side == Some(PLAYER)
        })
    }

    /// The base of the chosen realm, else the one with the most ore.
    fn base(&self) -> Option<TileId> {
        let answers = self.game.answers();
        let at = match self.own() {
            Some(Chosen::Unit(at) | Chosen::Tile(at)) => at,
            None => skills::payer(self.game)?.0,
        };
        answers.holding(at)?.realm.base
    }

    /// Its store: now, and what the next turn brings. Units that go dark count as if they ate, so it says why they do.
    /// In a rival's turn nobody can count on that.
    fn stock(&self) -> Option<(Store, Store)> {
        let state = self.game.state();
        if state.side != PLAYER {
            let own = |at: &&TileId| state.tiles[**at].side == Some(PLAYER);
            let stores = state.stores.iter().filter(|(at, _)| own(at)).map(|(_, store)| *store);
            return Some((stores.max_by_key(|store| store.ore)?, Store::default()));
        }
        let (answers, base) = (self.game.answers(), self.base()?);
        let now = *state.stores.get(&base)?;
        let mut next = *answers.forecast.state.stores.get(&base)?;
        next -= now;
        let here =
            |at: &&TileId| answers.holding(**at).is_some_and(|holding| holding.realm.base == Some(base));
        let dark = answers.dark.iter().filter(here).filter_map(|at| state.tiles[*at].unit);
        dark.for_each(|unit| next -= unit.rank.upkeep());
        Some((now, next))
    }

    /// For a unit that is done: the energy that its move costs once more.
    fn again(&self, at: TileId) -> Option<Stand> {
        let state = self.game.state();
        let all = |state: &State| state.stores.values().map(|store| store.energy).sum::<i32>();
        let (look, price) = match apply(state, Command::Again(at)) {
            Ok((next, _)) => (Look::Ready, all(state) - all(&next)),
            Err(Refusal::LacksEnergy { price, .. }) => (Look::Dear, price),
            Err(_) => return None,
        };
        let stand = Stand::new("twice", word!("key.move-again"), Press::Again(at));
        Some(Stand { form: Form::Energy(price), look, ..stand })
    }

    /// For a base: the energy that an ore costs.
    fn barter(&self, at: TileId) -> Option<Stand> {
        let look = match apply(self.game.state(), Command::Barter(at)) {
            Ok(_) => Look::Ready,
            Err(Refusal::LacksEnergy { .. }) => Look::Dear,
            Err(_) => return None,
        };
        let stand = Stand::new(skills::drawing(Skill::Barter), word!("key.barter"), Press::Barter(at));
        Some(Stand { form: Form::Energy(BARTER), look, ..stand })
    }

    /// A thing in this realm and what it costs.
    fn purchase(&self, what: Purchase, at: TileId) -> Option<Stand> {
        let holding = self.game.answers().holding(at)?;
        let price = holding.prices.iter().find(|(known, _)| *known == what)?.1;
        let (now, _) = self.stock()?;
        let name = controls::thing(what).text;
        let (sign, word) = match what {
            Purchase::Unit => ("key-rank-1", name.to_owned()),
            Purchase::Rank2 => ("key-rank-2", word!("key.rank", rank = 2)),
            Purchase::Rank3 => ("key-rank-3", word!("key.rank", rank = 3)),
            Purchase::Panels => ("panels", name.into()),
            Purchase::Drill => ("drill", name.into()),
            Purchase::Tower => ("tower", name.into()),
            Purchase::High => ("high-tower", name.into()),
        };
        let look = if now.ore < price { Look::Dear } else { Look::Ready };
        let stand = Stand::new(sign, name, Press::Buy(what));
        Some(Stand { word, form: Form::Price(price), look, ..stand })
    }

    /// What the chosen tile sells, or what a unit can get.
    fn purchases(&self, chosen: Chosen) -> Vec<Stand> {
        let state = self.game.state();
        match chosen {
            Chosen::Unit(at) => match state.tiles[at].unit.filter(|unit| unit.side == PLAYER) {
                Some(unit) if unit.acted => self.again(at).into_iter().collect(),
                Some(unit) if unit.rank == Rank::One => {
                    self.purchase(Purchase::Rank2, at).into_iter().collect()
                }
                Some(unit) if unit.rank == Rank::Two => {
                    self.purchase(Purchase::Rank3, at).into_iter().collect()
                }
                _ => Vec::new(),
            },
            Chosen::Tile(at) if state.tiles[at].side == Some(PLAYER) => {
                let sold = sells(&state.tiles[at]).into_iter().flatten();
                sold.filter_map(|what| self.purchase(what, at)).chain(self.barter(at)).collect()
            }
            Chosen::Tile(_) => Vec::new(),
        }
    }

    /// Nothing is chosen: all that can act and buy, then the way to the skills. `most`: so many
    /// have a place.
    fn things(&self, most: usize) -> Vec<Stand> {
        let useful = &self.game.answers().useful;
        let rank = |at: &TileId| {
            let rank = self.game.state().tiles[*at].unit.map_or(Rank::One, |unit| unit.rank);
            let sign = match rank {
                Rank::Three => "key-rank-3",
                Rank::Two => "key-rank-2",
                Rank::One => "key-rank-1",
            };
            let word = word!("key.rank", rank = rank as u8);
            Stand::thing(sign, word, word!("key.unit"), Press::Go(*at))
        };
        // Each base has a store of its own: with more than one the ore tells them apart.
        let many = useful.bases.len() > 1;
        let base = |at: &TileId| {
            let stand = Stand::thing("base", word!("key.base"), word!("key.base"), Press::Go(*at));
            let ore = self.game.state().stores.get(at).filter(|_| many).map(|store| store.ore);
            Stand { form: ore.map_or(stand.form, Form::Holds), ..stand }
        };
        // It shows a thing that can be built there.
        let land = |at: &TileId| {
            let holding = self.game.answers().holding(*at);
            let has = |what| holding.is_some_and(|all| all.prices.iter().any(|(known, _)| *known == what));
            let sign = match () {
                () if has(Purchase::Panels) => "panels",
                () if has(Purchase::Drill) => "drill",
                () if has(Purchase::Tower) => "tower",
                () => "panels",
            };
            Stand::thing(sign, word!("key.build"), word!("key.build"), Press::Go(*at))
        };
        let mut row: Vec<Stand> = useful.units.iter().map(rank).collect();
        row.extend(useful.bases.iter().map(base));
        row.extend(useful.land.iter().map(land));
        let skills = skills::cheapest(self.game).is_some();
        let most = most - usize::from(skills);
        // The way to the lesson is there, also where nothing else calls for it.
        if let Some(Press::Go(at)) = self.leads[0] {
            let known = row.iter().position(|stand| stand.press == Press::Go(at));
            let stands = self.game.state().tiles[at].unit.is_some();
            let lead = known.map(|known| row.remove(known));
            let lead = lead.unwrap_or_else(|| if stands { rank(&at) } else { land(&at) });
            row.insert(known.unwrap_or(row.len()).min(most - 1), lead);
        }
        row.truncate(most);
        let word = word!("key.skills");
        row.extend(skills.then(|| Stand::thing("skills", word, word, Press::Skills)));
        row
    }

    /// The same, each where it stood before in this turn. What is done leaves its place free.
    fn placed(&self, most: usize) -> Vec<Stand> {
        let mut now = self.things(most);
        if now.is_empty() {
            return now;
        }
        let mut row = Vec::new();
        for press in self.kept.into_iter().flatten() {
            let at = now.iter().position(|stand| stand.press == press);
            let free = Stand { gone: true, ..Stand::thing("", "", "", press) };
            row.push(at.map_or(free, |at| now.remove(at)));
        }
        row.append(&mut now);
        while row.len() > most {
            let free = row.iter().position(|stand| stand.gone).expect("there are no more things than places");
            row.remove(free);
        }
        row
    }

    /// What `kept` is from now on.
    pub fn keeps(&self, zones: &Zones) -> Option<[Option<Press>; MOST]> {
        let row = (self.own_turn() && self.own().is_none()).then(|| self.keys(zones).row)?;
        (!row.is_empty()).then(|| std::array::from_fn(|at| row.get(at).map(|stand| stand.press)))
    }

    /// Whether nothing is left that calls.
    pub fn is_done(&self) -> bool {
        let useful = &self.game.answers().useful;
        useful.units.is_empty() && useful.bases.is_empty() && useful.land.is_empty()
    }

    /// Whether something can be done there.
    fn calls(&self, at: TileId) -> bool {
        let useful = &self.game.answers().useful;
        [&useful.units, &useful.bases, &useful.land].iter().any(|all| all.contains(&at))
    }

    /// How much of all that called in this turn is done, from 0 to 1. What still flies is not.
    fn done(&self, flies: &[Flies]) -> f64 {
        let calls = |at: &TileId| self.calls(*at) || flies.iter().any(|(tile, ..)| tile == at);
        let kept = self.kept.iter().flatten();
        let tiles = kept.filter_map(|press| if let Press::Go(at) = press { Some(at) } else { None });
        let (all, left) = tiles.fold((0, 0), |(all, left), at| (all + 1, left + i32::from(calls(at))));
        if all == 0 { 0.0 } else { 1.0 - f64::from(left) / f64::from(all) }
    }

    fn keys(&self, zones: &Zones) -> Keys {
        if self.way == Way::Taken || !self.runs() {
            return Keys::default();
        }
        if !self.own_turn() {
            return Keys { main: vec![Stand::star(word!("key.faster"), Press::Faster)], ..Keys::default() };
        }
        let mut row = match self.own() {
            Some(chosen) => self.purchases(chosen),
            None => self.placed(THINGS[usize::from(zones.upright)] as usize),
        };
        let wins = self.game.answers().forecast.wins;
        let win = wins.then(|| Stand { look: Look::Next, ..Stand::new("win", word!("key.win"), Press::Win) });
        let look = if !wins && self.is_done() { Look::Next } else { Look::Ready };
        if !wins && look == Look::Ready {
            let leads =
                |stand: &&mut Stand| stand.on() && !stand.gone && self.leads.contains(&Some(stand.press));
            row.iter_mut().filter(leads).for_each(|stand| stand.look = Look::Next);
        }
        let end = Stand { look, ..Stand::star(word!("key.end"), Press::End) };
        let left = match self.chosen {
            Some(_) => Some(Stand::new("close", word!("key.close"), Press::Close)),
            None => self.game.can_undo().then(|| Stand::new("undo", word!("key.undo"), Press::Undo)),
        };
        Keys { main: left.into_iter().chain([end]).collect(), win, row }
    }

    /// Where these words stand: above the keys.
    pub fn plate(&self, zones: &Zones, told: &Told) -> Place {
        self.keys(zones).places(zones, told).plate
    }

    /// The lower edge of what stands above the keys.
    pub fn low(&self, zones: &Zones) -> i32 {
        let [_, y, _, height] = self.plate(zones, &Told::default());
        y + height
    }

    /// Where a finger hits a key.
    #[cfg(test)]
    pub fn hits(&self, zones: &Zones) -> Vec<(Press, Place)> {
        self.keys(zones)
            .laid(zones)
            .into_iter()
            .filter(|(stand, _)| !stand.gone)
            .map(|(stand, place)| (stand.press, place))
            .collect()
    }

    /// The keys that are white.
    #[cfg(test)]
    pub fn white(&self, zones: &Zones) -> Vec<Press> {
        let keys = self.keys(zones);
        let all = keys.main.into_iter().chain(keys.win).chain(keys.row);
        all.filter(|stand| stand.look == Look::Next).map(|stand| stand.press).collect()
    }

    /// The bar of land, behind all but the sky.
    pub fn draw_goal(&self, picture: &mut Picture, stage: &Stage) {
        let Some(circle) = stage.circle() else { return };
        let state = self.game.state();
        // On the night of a rival's turn a line of night would be lost.
        let border = if picture.sky == Tone::Night { Tone::Shade } else { Tone::Night };
        let mut draw = |parts: &[_], goals: &[_], cut, steps| {
            let bar = Bar { circle, parts, goals, cut, steps, border };
            bar.draw(picture, |x, y| stage.is_sky([x, y]));
        };
        let mine = Some(colour(state, PLAYER));
        let fills = |wanted: i32, comes: i32| {
            let part = f64::from(comes.max(0)) / f64::from(wanted);
            ([(part, mine)], [(1.0, mine.filter(|_| comes >= wanted))])
        };
        let (parts, goals) = match state.goal {
            Goal::Land { percent, .. } => {
                let Share { land, sides, open } = share(state, PLAYER);
                let land = land as f64;
                let own = |side: Side| sides[side as usize] as f64 / land;
                let rivals = || state.sides.iter().copied().filter(|side| *side != PLAYER);
                let mut end = 1.0 - rivals().map(own).sum::<f64>();
                let free = end - open as f64 / land;
                let mut parts = vec![(own(PLAYER), mine), (free, None), (end, Some(bar::OPEN))];
                let goal = (f64::from(percent) * land / 100.0).ceil() / land;
                let mut goals = vec![(goal, mine.filter(|_| own(PLAYER) >= goal))];
                let counts = super::rival::counts(state).map(|(side, _)| side);
                for side in rivals() {
                    end += own(side);
                    parts.push((end, Some(colour(state, side))));
                    // A rival who has enough has a line of his own, counted from his end.
                    if counts == Some(side) {
                        goals.push((end - goal, Some(colour(state, side))));
                    }
                }
                // Two are told apart by their ends of the bar, more of them by their cuts too.
                return draw(&parts, &goals, state.sides.len() > 2, 0);
            }
            Goal::Ore(wanted) => fills(wanted, self.comes().ore),
            Goal::Energy(wanted) => fills(wanted, self.comes().energy),
            Goal::Hold(turns) => fills(turns as i32, state.turn.min(turns) as i32),
        };
        let steps = if let Goal::Hold(turns) = state.goal { turns } else { 0 };
        draw(&parts, &goals, false, steps);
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
    fn stocks(&self, zones: &Zones, comes: Option<(TileId, i32)>) -> Vec<(Named, Stock)> {
        let Some((now, next)) = self.stock().filter(|_| self.runs()) else { return Vec::new() };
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
            stocks.push((named!("stock.ore"), ore));
        }
        if knows_energy(self.game.state()) {
            stocks.push((named!("stock.energy"), energy));
        }
        stocks
    }
}

/// Draws the store and gives its place.
fn draw_store(picture: &mut Picture, zones: &Zones, stocks: &[(Named, Stock)]) -> Place {
    let stocks: Vec<Stock> = stocks.iter().map(|(_, stock)| *stock).collect();
    store(picture, 10, zones.store(), zones.big, &stocks)
}

/// The finger on the keys, and how they move.
#[derive(Default)]
pub(crate) struct Hud {
    /// The finger that is down, where it went down, and whether it is still there.
    held: Option<(u32, Press, bool)>,
    over: Option<Press>,
    /// The keyboard has put it there, not the pointer.
    focus: bool,
    /// Ore that is still on its way to a base.
    pub comes: Option<(TileId, i32)>,
    /// A key that shakes, and for how many milliseconds.
    shaken: Option<(Press, f64)>,
    /// A key that was let go swings back.
    freed: Option<(Press, f64)>,
    /// Less motion: nothing beats.
    still: bool,
    flaps: Flaps<Option<Press>>,
    /// What still calls in this turn, and the middle of its key.
    stood: Vec<(TileId, [i32; 2])>,
    flies: Vec<Flies>,
    /// Commands of this turn at the last picture.
    commands: usize,
    /// The keys that stand there, and since when.
    since: Vec<(Press, f64)>,
    /// Milliseconds.
    now: f64,
}

/// The main key, Close or Undo, Win and the row have their own numbers, so that none moves another.
fn number(at: usize, keys: &Keys) -> usize {
    let (main, win) = (keys.main.len(), usize::from(keys.win.is_some()));
    match at {
        _ if at < main => at,
        _ if at < main + win => 2,
        _ => at - main - win + 3,
    }
}

impl Hud {
    /// Goes on by some seconds. True while something moves.
    pub fn step(&mut self, view: &View, zones: &Zones, seconds: f64, still: bool) -> bool {
        self.now += seconds * 1000.0;
        let keys = view.keys(zones);
        let mut wanted = vec![None; 3 + keys.row.len()];
        for (i, stand) in keys.main.iter().rev().chain(&keys.win).chain(&keys.row).enumerate() {
            wanted[number(i, &keys)] = (!stand.gone).then_some(stand.press);
        }
        // Nothing is under the pointer any more if another key stands there.
        self.over = self.over.filter(|over| *over == Press::Pause || wanted.contains(&Some(*over)));
        let since = |press: Press| {
            let known = self.since.iter().find(|(last, _)| *last == press);
            known.copied().unwrap_or((press, self.now))
        };
        self.since = wanted.iter().flatten().copied().map(since).collect();
        let fresh = self.since.iter().any(|(press, _)| self.is_fresh(*press));
        self.flaps.turn(self.now, still, wanted);
        self.shaken = self.shaken.map(|(press, ms)| (press, ms + seconds * 1000.0)).filter(|s| s.1 < 240.0);
        self.still = still;
        self.freed = self.freed.map(|(press, ms)| (press, ms + seconds * 1000.0));
        self.freed.take_if(|(_, ms)| still || *ms >= motion::SWING);
        self.fly(view, zones, &keys, seconds, still);
        self.flaps.moves(self.now)
            || self.shaken.is_some()
            || self.freed.is_some()
            || !self.flies.is_empty()
            || fresh
    }

    /// What is done leaves its key as a small star.
    fn fly(&mut self, view: &View, zones: &Zones, keys: &Keys, seconds: f64, still: bool) {
        self.flies.iter_mut().for_each(|(.., ms)| *ms += seconds * 1000.0);
        self.flies.retain(|(.., ms)| *ms < FLIGHT);
        let before = std::mem::replace(&mut self.commands, view.game.kept().len());
        // After Undo there may be less to do again, but nothing was done.
        if still || !view.own_turn() || self.commands < before {
            self.stood.clear();
            self.flies.clear();
        }
        let done = self.stood.extract_if(.., |(at, _)| !view.calls(*at));
        self.flies.extend(done.map(|(at, spot)| (at, spot, 0.0)));
        for (stand, [x, y, width, height]) in keys.laid(zones) {
            if let Press::Go(at) = stand.press
                && !stand.gone
            {
                self.stood.retain(|(known, _)| *known != at);
                self.stood.push((at, [x + width / 2, y + height / 2]));
            }
        }
    }

    /// Nobody can have seen this key yet.
    fn is_fresh(&self, press: Press) -> bool {
        let long = if matches!(press, Press::End | Press::Undo | Press::Win | Press::Buy(_)) {
            2.0 * SEEN
        } else {
            SEEN
        };
        let seen = |(last, since): &(Press, f64)| *last == press && self.now >= since + long;
        // Before the next picture nobody has seen what a closed screen leaves free. Pause always stands there.
        press != Press::Pause && !self.since.iter().any(seen)
    }

    /// The store and the pause sign.
    pub fn draw(&self, picture: &mut Picture, view: &View, zones: &Zones) {
        draw_store(picture, zones, &view.stocks(zones, self.comes));
        if view.runs() {
            draw_pause(picture, zones);
        }
    }

    pub fn draw_keys(&self, picture: &mut Picture, view: &View, zones: &Zones) {
        let keys = view.keys(zones);
        if let Some([x, y, width, height]) = keys.places(zones, &Told::default()).main.last() {
            let to = [x + width / 2, y + height * 3 / 8];
            for (_, from, ms) in &self.flies {
                let t = ms / FLIGHT;
                let part = t * t * (3.0 - 2.0 * t);
                let on = |from: i32, to: i32| from + (f64::from(to - from) * part).round() as i32;
                let spot = [on(from[0], to[0]), on(from[1], to[1])];
                shape::star(picture, spot, 9.0 * (1.0 - 0.4 * part), false, Tone::Snow);
            }
        }
        for (i, (stand, [x, y, width, height])) in keys.laid(zones).into_iter().enumerate() {
            if stand.gone {
                continue;
            }
            let held = self.held.is_some_and(|(_, press, on)| on && press == stand.press);
            let touch = match () {
                () if held => Held::Pressed,
                // It waits for its tile.
                () if view.buying.is_some_and(|what| stand.press == Press::Buy(what)) => Held::Pressed,
                () if self.over != Some(stand.press) => Held::None,
                () if self.focus => Held::Focus,
                () => Held::Over,
            };
            if stand.press == Press::Win {
                let place = [x, y, width, height];
                let larger = if touch == Held::None { 0 } else { 2 };
                motion::flap(picture, place, self.flaps.ms(number(i, &keys), self.now), |picture| {
                    self.draw_win(picture, place, larger);
                });
                continue;
            }
            let Stand { sign, form, look, .. } = *stand;
            let freed = self.freed.filter(|(press, _)| *press == stand.press).map(|(_, ms)| ms);
            let (ms, done) = (if self.still { 0.0 } else { self.now }, view.done(&self.flies));
            let side = (stand.press == Press::Faster).then_some(view.game.state().side as u8);
            let (word, state) = (&stand.word, look);
            let key = Key { sign, word, room: ALONE, form, state, touch, side, done, ms, freed };
            let aside = self.shaken.filter(|(press, _)| *press == stand.press);
            let place = [x + aside.map_or(0, |(_, ms)| motion::shake(ms)), y, width, height];
            let ms = self.flaps.ms(number(i, &keys), self.now);
            key.appear(picture, place, ms);
        }
    }

    /// A star of its own with flag and word. It floats.
    fn draw_win(&self, picture: &mut Picture, [x, y, width, height]: Place, larger: i32) {
        let up = if self.still { 0.0 } else { (self.now * 0.0017).sin() * 2.0 };
        let (x, y) = (x + width / 2, y + height / 2 + up.round() as i32);
        // A long word makes the star larger: its lower corners lie in the round part of it.
        let word = f64::from(text::width(word!("key.win"), false)) / 2.0;
        let least = (word.hypot(16.0) / shape::DEEP).min(37.0);
        let radius = f64::from(width / 2 - 4).max(least) + f64::from(larger);
        shape::burst(picture, [x, y], radius, [Tone::Snow, Tone::Night]);
        let flag = sprite(Sheet::SignsBig, "win");
        let ink = Paint { ink: Some(Tone::Night), ..Paint::default() };
        flag.draw(picture, x - flag.width / 2, y - 8 - flag.height / 2, ink);
        text::centred(picture, word!("key.win"), x, y + 7, false, Tone::Night);
    }

    /// The key that has just refused a tap.
    pub fn refused(&self) -> Option<Press> {
        self.shaken.filter(|(_, ms)| *ms == 0.0).map(|(press, _)| press)
    }

    /// The purchase under the finger or the pointer.
    pub fn pointed(&self) -> Option<Purchase> {
        if let Some(Press::Buy(what)) = self.pressed() { Some(what) } else { None }
    }

    /// The tile that the key under the finger or the pointer would choose.
    pub fn named(&self) -> Option<TileId> {
        if let Some(Press::Go(at)) = self.pressed() { Some(at) } else { None }
    }

    /// What the key under the finger or the pointer would do.
    pub fn pressed(&self) -> Option<Press> {
        self.held.map_or(self.over, |(_, press, on)| on.then_some(press))
    }

    /// The keyboard is on this pixel, or on no key.
    pub fn point(&mut self, view: &View, zones: &Zones, at: Option<(i32, i32)>) {
        self.over = at.and_then(|at| under(view, zones, at)).map(|(press, _)| press);
        self.focus = true;
    }

    /// Hands a touch in, before anything else gets it.
    pub fn touch(&mut self, view: &View, zones: &Zones, input: Input) -> Touch {
        let under = |x, y| under(view, zones, zones.pixel(x, y));
        match input {
            Input::Press { id, x, y } => {
                self.over = None;
                let Some((press, _)) = under(x, y) else { return Touch::Past };
                if self.is_fresh(press) {
                    return Touch::Held;
                }
                self.held = self.held.or(Some((id, press, true)));
                Touch::Held
            }
            Input::Move { id, x, y } => match &mut self.held {
                Some((finger, press, on)) if *finger == id => {
                    *on = under(x, y).is_some_and(|(now, _)| now == *press);
                    Touch::Held
                }
                _ => Touch::Past,
            },
            Input::Release { id, x, y } => match self.held {
                Some((finger, press, _)) if finger == id => {
                    self.held = None;
                    match under(x, y).filter(|(now, _)| *now == press) {
                        Some((_, true)) => {
                            self.freed = Some((press, 0.0));
                            Touch::Tap(press)
                        }
                        Some((_, false)) => {
                            self.shaken = Some((press, 0.0));
                            Touch::Held
                        }
                        None => Touch::Held,
                    }
                }
                _ => Touch::Past,
            },
            Input::Cancel { id } if self.held.is_some_and(|(finger, ..)| finger == id) => {
                self.held = None;
                Touch::Held
            }
            Input::Hover { x, y } => {
                (self.over, self.focus) = (under(x, y).map(|(press, _)| press), false);
                if self.over.is_some() { Touch::Held } else { Touch::Past }
            }
            _ => Touch::Past,
        }
    }

    /// The keys that only choose a tile are left out: the tile has a name of its own.
    pub fn controls(&self, view: &View, zones: &Zones) -> Vec<Control> {
        let keys = view.keys(zones);
        let mut keys = keys.laid(zones);
        // As they stand: the main key last.
        if !keys.is_empty() {
            keys.rotate_left(1);
        }
        let keys = keys.into_iter().filter(|(stand, _)| !stand.gone && !matches!(stand.press, Press::Go(_)));
        let control =
            |(stand, place): (&Stand, _)| Control { name: stand.name.into(), place, on: stand.on() };
        let mut controls: Vec<Control> = keys.map(control).collect();
        if view.runs() {
            controls.push(control_pause(zones));
        }
        let stocks = view.stocks(zones, self.comes);
        let mut left = 10;
        for (i, (name, Stock { now, next, .. })) in stocks.iter().enumerate() {
            let [x, y, width, height] = draw_store(&mut zones.floor(), zones, &stocks[..=i]);
            let place = [left, y, x + width - left, height];
            let name = word!("said.stock", what = *name, now = *now, next = signed(*next));
            controls.push(Control { name, place, on: false });
            left = x + width;
        }
        controls
    }
}

/// Where the pause sign stands.
pub(super) fn pause(zones: &Zones) -> Place {
    let sign = zones.sign("pause");
    let y = zones.store() + if zones.big { 0 } else { 1 };
    [zones.width - 10 - sign.width, y, sign.width, sign.height]
}

pub(super) fn draw_pause(picture: &mut Picture, zones: &Zones) {
    let [x, y, ..] = pause(zones);
    let ink = Paint { ink: Some(picture.ink()[0]), ..Paint::default() };
    zones.sign("pause").draw(picture, x, y, ink);
}

pub(super) fn control_pause(zones: &Zones) -> Control {
    Control { name: word!("said.pause").into(), place: finger(pause(zones), zones.points), on: true }
}

/// Whether a finger lifts on the pause sign.
pub(super) fn is_pause(zones: &Zones, input: Input) -> bool {
    let Input::Release { x, y, .. } = input else { return false };
    let ((x, y), [left, top, width, height]) = (zones.pixel(x, y), finger(pause(zones), zones.points));
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

/// Whether a key has this pixel.
pub(super) fn is_key(view: &View, zones: &Zones, at: (i32, i32)) -> bool {
    under(view, zones, at).is_some()
}

/// The key that lies there, and whether it can be used.
fn under(view: &View, zones: &Zones, (x, y): (i32, i32)) -> Option<(Press, bool)> {
    let inside = |[left, top, width, height]: Place| {
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    };
    let keys = view.keys(zones);
    // On an arc the corners of two places lie over each other.
    let far =
        |[left, top, width, height]: Place| (2 * (x - left) - width).pow(2) + (2 * (y - top) - height).pow(2);
    let hit = keys.laid(zones).into_iter().filter(|(stand, place)| !stand.gone && inside(*place));
    let key = hit.min_by_key(|(_, place)| far(*place));
    let pause = (view.runs() && inside(finger(pause(zones), zones.points))).then_some((Press::Pause, true));
    key.map(|(stand, _)| (stand.press, stand.on())).or(pause)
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
    // Two units of rank 1: the pointer is on the key of the second one.
    ("named", || {
        let mut play = Play::scene(game(&red_and_blue("5 7", "red rank1 8 41\nred rank2 42", ""), None));
        play.hud.over = Some(Press::Go(41));
        Box::new(play)
    }),
    ("goal", || Box::new(Play::scene(met()))),
    ("goal-on", || {
        let mut game = met();
        for _ in 0..2 {
            game.send(Command::End).expect("the player goes on");
            while game.rival().is_some() {}
            // Blue has taken a tile, red takes one for it.
            let claims = |from: &TileId| Some((*from, *game.answers().ways(*from)?.claim.first()?));
            let (from, to) = game.answers().useful.units.iter().find_map(claims).expect("land is left");
            game.send(Command::Move { from, to }).expect("the unit can go there");
        }
        Box::new(Play::scene(game))
    }),
];

/// The goal is met in this turn.
fn met() -> Match {
    let state = "sides red blue\nred 2 3 5 6 8 36-42 66 87\nblue 15 34 35\nbase 34 40\ndrill 37\npanels 6\n\
                 store 40 6 9\nstreak 2 0 0 0\nred rank1 8! 41! 66!\nred rank2 42!";
    game(state, Some(38))
}

#[cfg(test)]
mod tests {
    use rules::{Cover, planets};

    use super::*;
    use crate::place::Place as _;
    use crate::play::rival;
    use crate::play::stage::{Room, Stage};
    use crate::play::table::Table;

    const READY: &str = "red rank1 8 41!\nred rank2 42";
    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    fn scene(name: &str) -> crate::Game {
        let mut game = crate::Game::scene(name).unwrap();
        game.input(Input::Still(true));
        game.input(Input::Screen(PHONE));
        game.frame(0.0);
        game
    }

    fn tap(hud: &mut Hud, view: &View, wanted: Press) -> Touch {
        let zones = Zones::new(&PHONE);
        for seconds in [0.0, 1.0] {
            hud.step(view, &zones, seconds, true);
        }
        let hits = view.hits(&zones);
        let place =
            hits.iter().find(|(press, _)| *press == wanted).map_or(pause(&zones), |(_, place)| *place);
        let [x, y, ..] = place.map(|pixels| pixels + 5);
        let (x, y) = (x as f32 * zones.scale + 1.0, y as f32 * zones.scale - zones.above + 1.0);
        assert_eq!(hud.touch(view, &zones, Input::Press { id: 1, x, y }), Touch::Held);
        hud.touch(view, &zones, Input::Release { id: 1, x, y })
    }

    #[test]
    fn a_key_that_is_too_dear_shakes_and_does_nothing_else() {
        let mut game = scene("dear");
        game.frame(1.0);
        let (before, controls) = (game.picture().clone(), game.controls());
        let unit = controls.iter().find(|control| control.name == "Unit").unwrap();
        assert!(!unit.on);
        let [x, y, ..] = unit.place.map(|pixels| (pixels * 3 + 30) as f32);
        game.input(Input::Press { id: 1, x, y });
        game.frame(0.02);
        game.input(Input::Release { id: 1, x, y });
        assert!(game.frame(0.02).next.is_some());
        assert_ne!(*game.picture(), before);
        // The plate has said why.
        game.frame(3.0);
        assert_eq!(*game.picture(), before);
        assert_eq!(game.controls(), controls);
    }

    #[test]
    fn the_tile_of_the_key_under_a_finger_has_a_frame() {
        let game = game(&red_and_blue("5 7", "red rank1 8 41", ""), None);
        let (zones, mut hud) = (Zones::new(&PHONE), Hud::default());
        let mut hand = Hand::default();
        let keys = hand.view(&game).hits(&zones);
        for at in [8, 41] {
            let [x, y, ..] = keys.iter().find(|(press, _)| *press == Press::Go(at)).unwrap().1;
            hud.point(&hand.view(&game), &zones, Some((x + 5, y + 5)));
            hand.named = hud.named();
            assert_eq!(hand.marks(&game).named, Some(at));
        }
        hud.point(&hand.view(&game), &zones, None);
        assert_eq!(hud.named(), None);
    }

    #[test]
    fn a_tap_says_what_it_asks_for() {
        let more = "red 39\ntower 6\nallow unit rank2 rank3 panels drill tower high";
        let game = game(&red_and_blue("12 7", READY, more).replace("panels 6\n", ""), Some(38));
        let view = |chosen| View {
            game: &game,
            chosen,
            buying: None,
            way: Way::Open,
            kept: [None; MOST],
            leads: [None; 2],
        };
        let (nothing, view, land, tower) = (
            view(None),
            view(Some(Chosen::Tile(40))),
            view(Some(Chosen::Tile(39))),
            view(Some(Chosen::Tile(6))),
        );
        let hud = &mut Hud::default();
        for (view, press) in [
            (&nothing, Press::Undo),
            (&view, Press::Close),
            (&view, Press::Buy(Purchase::Unit)),
            (&land, Press::Buy(Purchase::Tower)),
            (&land, Press::Buy(Purchase::Panels)),
            (&land, Press::Buy(Purchase::Drill)),
            (&tower, Press::Buy(Purchase::High)),
            (&nothing, Press::Go(42)),
            (&view, Press::End),
            (&view, Press::Pause),
        ] {
            assert_eq!(tap(hud, view, press), Touch::Tap(press));
        }
        let zones = Zones::new(&PHONE);
        for (view, count) in [(&view, 3), (&land, 5), (&tower, 3)] {
            assert_eq!(view.hits(&zones).len(), count);
        }
        assert_eq!(hud.touch(&view, &zones, Input::Press { id: 1, x: 390.0, y: 800.0 }), Touch::Past);
    }

    #[test]
    fn what_a_level_does_not_allow_does_not_exist() {
        let levels = campaign();
        let names = |level: usize, chosen: fn(&Match) -> Chosen| {
            let game = Match::start(&levels[level - 1]);
            let view = View {
                game: &game,
                chosen: Some(chosen(&game)),
                buying: None,
                way: Way::Open,
                kept: [None; MOST],
                leads: [None; 2],
            };
            let controls = Hud::default().controls(&view, &Zones::new(&PHONE));
            let first = |control: Control| control.name.split(' ').next().unwrap().to_owned();
            controls.into_iter().map(first).collect::<Vec<_>>()
        };
        let base = |game: &Match| Chosen::Tile(game.answers().realms[0].realm.base.unwrap());
        let unit = |game: &Match| Chosen::Unit(game.answers().useful.units[0]);
        assert_eq!(names(1, unit), ["Close", "End", "Pause"]);
        assert_eq!(names(2, base), ["Close", "Unit", "End", "Pause", "Ore"]);
        assert_eq!(names(4, unit), ["Close", "Rank", "End", "Pause", "Ore"]);
        let land = |game: &Match| {
            let bare = |at: &TileId| {
                let tile = game.state().tiles[*at];
                tile.side == Some(PLAYER) && tile.cover == Cover::Empty && tile.unit.is_none()
            };
            Chosen::Tile((0..).find(bare).unwrap())
        };
        assert_eq!(names(5, base), ["Close", "End", "Pause", "Ore", "Energy"]);
        assert_eq!(names(6, base), ["Close", "Unit", "End", "Pause", "Ore", "Energy"]);
        assert_eq!(names(6, land), ["Close", "Panels", "Drill", "End", "Pause", "Ore", "Energy"]);
    }

    #[test]
    fn after_a_loss_too_each_key_of_the_row_does_something() {
        let mut game = rival::attack("red 6 38-42 63\nred rank1 38 39 63\npanels 41\nstore 40 5 7");
        while game.rival().is_some() {}
        assert!(!game.lost().units.is_empty() && !game.lost().land.is_empty());
        let row = Hand::default().view(&game).keys(&Zones::new(&PHONE)).row;
        let useful = &game.answers().useful;
        let acts =
            |at: &TileId| [&useful.units, &useful.bases, &useful.land].iter().any(|all| all.contains(at));
        assert!(!row.is_empty());
        assert!(row.iter().all(|stand| matches!(stand.press, Press::Go(at) if acts(&at))));
    }

    #[test]
    fn the_end_of_the_turn_is_the_next_step_when_nothing_is_left() {
        let look = |ore: i32, units: &str| {
            let game = game(&red_and_blue(&format!("{ore} 7"), units, "allow unit"), None);
            let view = View {
                game: &game,
                chosen: None,
                buying: None,
                way: Way::Open,
                kept: [None; MOST],
                leads: [None; 2],
            };
            let keys = view.keys(&Zones::new(&PHONE));
            (keys.row.len(), keys.main.last().unwrap().look)
        };
        let done = "red rank1 8! 41!\nred rank2 42!";
        assert_eq!(look(2, done), (0, Look::Next));
        assert_eq!(look(9, done), (1, Look::Ready));
        assert_eq!(look(2, READY), (2, Look::Ready));
    }

    #[test]
    fn a_unit_that_is_done_flies_into_the_star_and_undo_takes_that_back() {
        let mut game = game(&red_and_blue("2 7", READY, ""), None);
        let (zones, hand, mut hud) = (Zones::new(&PHONE), Hand::default(), Hud::default());
        let mut step = |game: &Match, seconds, still| {
            hud.step(&hand.view(game), &zones, seconds, still);
            hud.flies.iter().map(|(at, ..)| *at).collect::<Vec<_>>()
        };
        assert!(step(&game, 0.1, false).is_empty());
        let to = game.answers().ways(8).unwrap().claim[0];
        for still in [false, true] {
            game.send(Command::Move { from: 8, to }).unwrap();
            let flies: &[TileId] = if still { &[] } else { &[8] };
            assert_eq!(step(&game, 0.1, still), flies);
            game.undo();
            assert!(step(&game, 0.1, still).is_empty());
        }
        game.send(Command::Move { from: 8, to }).unwrap();
        step(&game, 0.1, false);
        assert!(step(&game, FLIGHT / 1000.0, false).is_empty());
    }

    /// Upright, Undo stands where Back stood.
    #[test]
    fn who_taps_back_twice_does_not_lose_what_he_has_learnt() {
        const HEARD: &str = "heard start32 claim ore rival warn energy dark base skill\n";
        let mut table = Table::on(PHONE, Some(HEARD), Play::start(32, false));
        table.press("Skills");
        // Learn takes no tap at once.
        table.play.frame(&mut table.shared, 1.0, &mut table.picture);
        table.press("Learn");
        assert!(matches!(table.game().kept(), [Command::Learn(..)]));
        let [x, y, width, height] = table.control("Back").unwrap();
        let (x, y) = table.place([x + width / 2, y + height / 2]);
        for frames in [0, 1, 4, 5] {
            for _ in 0..frames {
                table.play.frame(&mut table.shared, 0.05, &mut table.picture);
            }
            table.play.input(&mut table.shared, Input::Press { id: 1, x, y });
            table.play.input(&mut table.shared, Input::Release { id: 1, x, y });
            assert!(matches!(table.game().kept(), [Command::Learn(..)]), "after {frames} pictures");
        }
        assert!(table.control("Back").is_none());
        table.play.frame(&mut table.shared, 1.0, &mut table.picture);
        table.press("Undo");
        assert_eq!(table.game().kept(), []);
    }

    #[test]
    fn nobody_wins_by_the_end_of_a_turn_and_playing_on_costs_nothing() {
        // Without a unit nothing is lost either.
        let first = "sides red blue\ngoal land 40 turns 1\nred 2 3 5 6 8 36-42 66 87\nblue 15 34 35\n\
                     base 34 40\npanels 6\nstore 40 6 9";
        let open = || {
            let mut table = Table::on(PHONE, None, Play::scene(game(first, None)));
            // One turn is good, so that each one more takes something.
            table.shared.levels.iter_mut().for_each(|level| level.par = Some(1));
            table
        };
        let offers =
            |table: &Table| table.play.line.said().iter().any(|said| said.starts_with("You can win"));
        let mut at_once = open();
        assert!(offers(&at_once));
        at_once.press("Win");
        assert_eq!(at_once.shared.save.best.values().collect::<Vec<_>>(), [&100]);

        let mut later = open();
        for _ in 0..3 {
            later.press("End turn");
            assert_eq!(later.game().winner(), None);
            assert!(later.control("Win").is_some() && !offers(&later));
        }
        later.press("Win");
        assert_eq!(later.shared.save.best, at_once.shared.save.best);
    }

    #[test]
    fn no_key_lies_over_a_base_or_a_unit_when_a_match_opens() {
        let desktop = Screen { width: 1440, height: 900, density: 1.0, covered: [0.0; 4] };
        let tablet = Screen { width: 2048, height: 1536, density: 2.0, covered: [0.0; 4] };
        let window = Screen { width: 585, height: 745, density: 1.0, covered: [0.0; 4] };
        let lying = Screen { width: 1688, height: 780, density: 2.0, covered: [0.0, 47.0, 21.0, 47.0] };
        let square = Screen { width: 1000, height: 960, density: 1.0, covered: [0.0; 4] };
        for screen in [PHONE, desktop, tablet, window, lying, square] {
            let zones = Zones::new(&screen);
            for level in planets() {
                let game = Match::start(level);
                let hits = Hand::default().view(&game).hits(&zones);
                let mut stage = Stage::new(&level.first);
                stage.step(0.0, Room::of(&zones), true);
                let tiles = level.first.tiles.iter().enumerate();
                for (at, _) in tiles.filter(|(_, tile)| tile.unit.is_some() || tile.cover == Cover::Base) {
                    let spots = [stage.top(at), stage.at(at, 0.0)].into_iter().flatten();
                    for [x, y] in spots {
                        let hides = |(_, [left, top, width, height]): &(Press, Place)| {
                            (*left..left + width).contains(&x) && (*top..top + height).contains(&y)
                        };
                        assert!(!hits.iter().any(hides), "{at} on planet {} at {x} {y}", level.id);
                    }
                }
            }
        }
    }

    #[test]
    fn report() {
        let window = Screen { width: 585, height: 745, density: 1.0, covered: [0.0; 4] };
        let zones = Zones::new(&window);
        crate::words::in_widest(|| {
            for hard in [false, true] {
                for level in planets() {
                    let level = crate::match_::played(level, hard);
                    let game = Match::start(&level);
                    let mut stage = Stage::of(&level.first, game.scenery());
                    let plate = Hand::default().view(&game).plate(&zones, &super::super::line::goal(&game).told())[1];
                    stage.clears(Room::of(&zones), || Some(plate));
                    stage.step(0.0, Room::of(&zones), true);
                    let [_, y, r] = stage.air().unwrap();
                    let lies = stage.report();
                    println!("{} {hard} north {} n {} plate {plate} planet {y:.0} {r:.0}: {lies}", level.id, game.scenery().north, level.first.n);
                }
            }
        });
    }
}
