//! What can be pressed, with a name in words: for screen readers, keyboards and tests.

use kit::{Picture, Tone};
use rules::{
    Command, Cover, Goal, Level, Purchase, Rank, Side, State, TileId, apply, campaign, guard, neighbours,
};

use crate::match_::{Match, PLAYER, called};
use crate::place::{Frame, Place, Shared};
use crate::play::hand::{self, Hand};
use crate::play::hud::{Chosen, Zones};
use crate::play::signs::{self, Sign};
use crate::play::stage::Stage;
use crate::play::{Play, line, lost};
use crate::scenes::Scene;
use crate::words::{self, Named, named, word};
use crate::{Input, Screen};

#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    pub name: String,
    /// Left, top, width, height in pixels of the picture.
    pub place: [i32; 4],
    pub on: bool,
}

impl Control {
    /// For a border: 0 off, 1 on, 2 on and a link that leaves the game.
    pub(crate) fn kind(&self) -> u8 {
        if self.name == word!("pause.privacy") { 2 } else { self.on.into() }
    }

    /// In which language its name is read: that of the game, but a language in the list is named in its own.
    pub(crate) fn language(&self) -> &'static str {
        words::own().find(|(_, own)| *own == self.name).map_or(words::spoken(), |(language, _)| language)
    }

    /// For a border, in one line: left, top, width, height in pixels of the picture, kind, language, name.
    pub fn line(&self) -> String {
        let [left, top, width, height] = self.place;
        format!("{left} {top} {width} {height} {} {} {}", self.kind(), self.language(), self.name)
    }

    /// Where a finger presses it, in screen pixels.
    pub(crate) fn finger(&self, screen: &Screen) -> (f32, f32) {
        let [x, y, width, height] = self.place;
        let scale = screen.scale() as f32;
        let above = (screen.height as f32 / scale).ceil() * scale - screen.height as f32;
        let (x, y) = (x + width / 2, y + (height / 2).min(12));
        (x as f32 * scale + 0.5, y as f32 * scale - above + 0.5)
    }
}

/// A tile with a sign, a ring or a stone.
pub(crate) struct Stop {
    pub at: TileId,
    name: String,
    /// A tap does something.
    pub on: bool,
}

/// First where the hand can act, then what else can be chosen, then what only tells something.
pub(crate) fn stops(game: &Match, hand: &Hand) -> Vec<Stop> {
    let state = game.state();
    if state.side != PLAYER || state.winner.is_some() {
        return Vec::new();
    }
    let signs = signs::signs(game, hand, None);
    let chosen = hand.chosen.map(|(Chosen::Unit(at) | Chosen::Tile(at))| at);
    let (calls, tells): (Vec<&Sign>, Vec<&Sign>) =
        signs.iter().partition(|sign| matches!(sign.name, "lamp" | "ore" | "dark"));
    let calls = calls.iter().map(|sign| sign.at).filter(|at| Some(*at) != chosen);
    let tells = tells.iter().map(|sign| (sign.at, false));
    // A unit that is done, but could move again.
    let done = |at: &TileId| {
        state.tiles[*at].unit.is_some_and(|unit| unit.acted) && apply(state, Command::Again(*at)).is_ok()
    };
    let again = (0..state.tiles.len()).filter(done);
    let all = if hand.chosen.is_none() { 0..state.tiles.len() } else { 0..0 };
    let sites: Vec<TileId> = all.filter(|at| hand::pays(game, *at)).collect();
    let on =
        hand.stops(game).into_iter().chain(calls).chain(chosen).chain(again).chain(sites.iter().copied());
    let on = on.map(|at| (at, true));
    let mut stops: Vec<Stop> = Vec::new();
    for (at, on) in on.chain(tells) {
        if stops.iter().any(|stop| stop.at == at) {
            continue;
        }
        let sign = signs.iter().find(|sign| sign.at == at).map(|sign| sign.name);
        let more = match sign {
            _ if chosen == Some(at) => word!("said.chosen"),
            Some("lamp") => word!("said.can-move"),
            Some("ore") => word!("said.can-build"),
            Some("dark") => word!("said.goes-dark"),
            Some("target") => word!("said.can-be-taken"),
            Some("rubble") => word!("said.lost"),
            Some("energy-out") => word!("said.no-energy"),
            Some("cost") => word!("said.takes-energy"),
            Some("link") => word!("said.joins"),
            Some("need-2" | "need-3" | "high-tower") if state.tiles[at].side == Some(PLAYER) => {
                word!("said.guarded")
            }
            Some("need-2") if guarded(state, at) => word!("said.guarded-rank-2"),
            Some("need-3") if guarded(state, at) => word!("said.guarded-rank-3"),
            Some("high-tower") => word!("said.guarded-never"),
            Some("need-2") => word!("said.needs-rank-2"),
            Some("need-3") => word!("said.needs-rank-3"),
            _ if sites.contains(&at) => word!("said.can-build"),
            _ => "",
        };
        stops.push(Stop { at, name: words::commas(&[&tile(state, at), more]), on });
    }
    stops
}

/// By something of its owner on a tile beside it.
fn guarded(state: &State, at: TileId) -> bool {
    let by = |near: &TileId| state.tiles[at].side.and_then(|side| guard(state, *near, side)).is_some();
    neighbours(state.n, at).iter().any(by)
}

/// What stands on a tile and whose it is: "unit, rank 1", "base, blue", "land, free".
fn tile(state: &State, at: TileId) -> String {
    let tile = &state.tiles[at];
    let unit = tile.unit.map_or(String::new(), |unit| word!("said.unit", rank = unit.rank as u8));
    let land = tile.cover == Cover::Empty && tile.unit.is_none();
    let cover = if tile.cover == Cover::Empty && !land { "" } else { line::thing_of(tile.cover).text };
    let whose = match tile.side {
        None => word!("said.free"),
        Some(PLAYER) if !land => "",
        Some(PLAYER) => word!("said.yours"),
        Some(side) => whose(state, side).text,
    };
    words::commas(&[cover, &unit, whose])
}

/// `blue`, where no sentence starts.
pub(crate) fn whose(state: &State, side: Side) -> Named {
    match called(state, side) {
        Side::Red => named!("whose.red"),
        Side::Yellow => named!("whose.yellow"),
        Side::Green => named!("whose.green"),
        Side::Blue => named!("whose.blue"),
    }
}

/// The tiles as controls. One that is turned away waits at the left edge.
pub(crate) fn tiles(stops: Vec<Stop>, n: usize, stage: &Stage, zones: &Zones) -> Vec<Control> {
    let place = |at: TileId| {
        let Some([x, y]) = stage.at(at, 0.0) else { return [0, zones.height / 2, 12, 12] };
        let far = |[a, b]: [i32; 2]| (a - x).abs().max((b - y).abs());
        let beside = neighbours(n, at).iter().filter_map(|at| stage.at(*at, 0.0));
        let size = beside.map(far).max().unwrap_or(0).max(12);
        [x - size / 2, y - size / 2, size, size]
    };
    stops.into_iter().map(|stop| Control { place: place(stop.at), name: stop.name, on: stop.on }).collect()
}

/// What a screen reader says of a match, one thing a line: what is chosen, the turn, what the rivals have and
/// what was lost, the goal.
pub(crate) fn said(game: &Match, hand: &Hand) -> Vec<String> {
    let state = game.state();
    if state.side != PLAYER {
        return vec![String::new(), word!("said.turn-of", side = whose(state, state.side))];
    }
    vec![chosen(game, hand), word!("said.turn", turn = state.turn + 1), news(game), goal(game)]
}

/// The tile in hand and what can be bought there.
fn chosen(game: &Match, hand: &Hand) -> String {
    let Some(Chosen::Unit(at) | Chosen::Tile(at)) = hand.chosen else { return String::new() };
    if let Some(what) = hand.buying {
        return word!("said.choose-for", thing = thing(what));
    }
    let state = game.state();
    let own = state.tiles[at].side == Some(PLAYER);
    let rank = state.tiles[at].unit.map(|unit| unit.rank);
    let fits = |what: &Purchase| match (hand.chosen, what) {
        (Some(Chosen::Unit(_)), Purchase::Rank2) => rank == Some(Rank::One),
        (Some(Chosen::Unit(_)), Purchase::Rank3) => rank == Some(Rank::Two),
        (Some(Chosen::Tile(_)), _) => hand::sells(&state.tiles[at]).contains(&Some(*what)),
        _ => false,
    };
    let prices = game.answers().holding(at).filter(|_| own).map_or(&[][..], |holding| &holding.prices);
    let prices = prices.iter().filter(|(what, _)| fits(what));
    let mut words = vec![tile(state, at), word!("said.chosen").into()];
    words.extend(prices.map(|(what, ore)| word!("said.price", thing = thing(*what), ore = *ore)));
    if matches!(hand.chosen, Some(Chosen::Tile(_))) && !hand.stops(game).is_empty() {
        words.push(word!("said.choose").into());
    }
    words::commas(&words)
}

/// A thing on a key, by its spoken name.
pub(crate) fn thing(what: Purchase) -> Named {
    match what {
        Purchase::Unit => named!("key.unit"),
        Purchase::Rank2 | Purchase::Rank3 => named!("key.rank-up"),
        Purchase::Panels => named!("key.panels"),
        Purchase::Drill => named!("key.drill"),
        Purchase::Tower => named!("key.tower"),
        Purchase::High => named!("key.high-tower"),
    }
}

fn news(game: &Match) -> String {
    let state = game.state();
    let mut parts = Vec::new();
    for &side in state.sides.iter().filter(|side| **side != PLAYER) {
        let own = || state.tiles.iter().filter(|tile| tile.side == Some(side));
        let units = own().filter(|tile| tile.unit.is_some()).count();
        parts.push(word!("said.rival", side = whose(state, side), land = own().count(), units = units));
    }
    if let Some(lost) = lost::open(game) {
        let (units, land, bases) = (lost.units.len(), lost.land.len(), lost.bases.len());
        let counts = [
            (units, word!("said.lost-units", units = units)),
            (land, word!("said.lost-land", land = land)),
            (bases, word!("said.lost-bases", bases = bases)),
        ];
        parts.extend(counts.into_iter().filter(|(count, _)| *count > 0).map(|(_, words)| words));
    }
    words::said(&parts)
}

fn goal(game: &Match) -> String {
    let state = game.state();
    let answers = game.answers();
    let goal = match state.goal {
        Goal::Land { percent, turns } => {
            let land = state.tiles.iter().filter(|tile| tile.land).count();
            let own = state.tiles.iter().filter(|tile| tile.side == Some(PLAYER)).count();
            let wanted = (percent as usize * land).div_ceil(100);
            let held = answers.forecast.state.streak[PLAYER as usize].min(turns);
            let rival =
                state.tiles.iter().filter(|tile| tile.side.is_some_and(|side| side != PLAYER)).count();
            if percent == 100 && rival > 0 && state.fog.is_none() {
                word!("said.goal-last", land = rival)
            } else {
                word!("said.goal-land", own = own, wanted = wanted, held = held, turns = turns)
            }
        }
        Goal::Ore(wanted) => word!("said.goal-ore", wanted = wanted),
        Goal::Energy(wanted) => word!("said.goal-energy", wanted = wanted),
        Goal::Hold(turns) => {
            word!("said.goal-hold-out", turns = turns, left = turns.saturating_sub(state.turn))
        }
    };
    let can_win = if answers.forecast.wins { word!("said.can-win") } else { "" };
    words::said(&[goal, can_win.into()])
}

/// Four sides on the largest planet, all in one colour: they are told apart without it.
struct Grey(Box<dyn Place>);

impl Place for Grey {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        self.0.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let frame = self.0.frame(shared, seconds, picture);
        for tone in picture.tones.iter_mut().filter(|tone| (0..4).any(|side| **tone == Tone::side(side))) {
            *tone = Tone::side(0);
        }
        frame
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.0.controls(shared)
    }
}

pub(crate) const SCENES: &[Scene] = &[("sides", || {
    // The sides grow around one tile, each from its own neighbour of it.
    let beside = neighbours(6, 139);
    let mut taken: Vec<(TileId, usize)> = (0..4).map(|side| (beside[side * 5 / 3], side)).collect();
    for next in 0..80 {
        let (at, side) = taken[next];
        for &at in neighbours(6, at) {
            if !taken.iter().any(|(known, _)| *known == at) {
                taken.push((at, side));
            }
        }
    }
    let mut state = String::from("planet 6\nsides red yellow green blue\nland");
    taken.iter().for_each(|(at, _)| state += &format!(" {at}"));
    for (side, name) in ["red", "yellow", "green", "blue"].iter().enumerate() {
        let own: Vec<_> = taken.iter().filter(|(_, whose)| *whose == side).map(|(at, _)| at).collect();
        state += &format!("\n{name}");
        own.iter().for_each(|at| state += &format!(" {at}"));
        state += &format!("\nbase {}\n{name} rank1 {}\n{name} rank2 {}", own[1], own[4], own[9]);
        state += &format!("\npanels {} {}\ndrill {}", own[6], own[12], own[8]);
    }
    let first = state.parse().expect("a scene has a state that can be read");
    Box::new(Grey(Box::new(Play::scene(Match::start(&Level { first, ..campaign().swap_remove(16) })))))
})];

#[cfg(test)]
pub(crate) mod tests {
    use rules::planets;

    use super::*;
    use crate::{Game, Key};

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    /// Someone who plays without seeing it: with keys, or with the names of the controls.
    pub struct Blind {
        pub game: Game,
        keys: bool,
    }

    impl Blind {
        pub fn new(game: Game, keys: bool) -> Self {
            Self::on(PHONE, game, keys)
        }

        pub fn on(screen: Screen, mut game: Game, keys: bool) -> Self {
            game.input(Input::Still(true));
            game.input(Input::Screen(screen));
            let mut blind = Self { game, keys };
            blind.wait();
            blind
        }

        /// Until nothing moves and the ring is silent.
        fn wait(&mut self) {
            let speaks = |blind: &Self| blind.find("Go on").is_some();
            let rests = (0..400).any(|_| self.game.frame(0.1).next.is_none() || speaks(self));
            assert!(rests, "something moves for ever");
            if speaks(self) {
                self.game.input(if self.keys { Input::Key(Key::Accept) } else { Input::Control(0) });
                self.wait();
            }
        }

        fn key(&mut self, key: Key) {
            self.game.input(Input::Key(key));
            self.wait();
        }

        fn names(&self) -> Vec<String> {
            self.game
                .controls()
                .into_iter()
                .filter(|control| control.on)
                .map(|control| control.name)
                .collect()
        }

        /// The first control whose name has these words.
        pub fn find(&self, words: &str) -> Option<String> {
            self.names().into_iter().find(|name| name.contains(words))
        }

        pub fn press(&mut self, name: &str) {
            if !self.keys {
                let known = |control: &Control| control.on && control.name == name;
                let at = self.game.controls().iter().position(known);
                self.game.input(Input::Control(at.unwrap_or_else(|| panic!("there is {name}"))));
                return self.wait();
            }
            // On the map that is the star, and the place has the focus.
            for _ in 0..if name == "Play" { 0 } else { 60 } {
                if self.game.said().lines().next() == Some(name) {
                    break;
                }
                self.key(Key::Next);
            }
            self.key(Key::Accept);
        }

        /// Wins the match on this planet.
        pub fn wins(&mut self, planet: &str) -> bool {
            let yours = format!("{planet} is yours");
            for _ in 0..30 {
                while let Some(unit) = self.find("can move") {
                    self.press(&unit);
                    let to = ["base, blue", "can be taken", "land, blue", "land, free", "land, yours"];
                    let Some(to) = to.iter().find_map(|words| self.find(words)) else { break };
                    self.press(&to);
                    if self.game.said().contains(&yours) {
                        return true;
                    }
                }
                if let Some(base) = self.find("can build") {
                    self.press(&base);
                    if let Some(to) = self.find("land, ") {
                        self.press(&to);
                    }
                    // The new one is in hand and can go on at once.
                    let goes = self.find("unit, rank 1, chosen").and_then(|_| self.find("land, free"));
                    if let Some(to) = goes {
                        self.press(&to);
                    }
                }
                if self.game.said().contains(&yours) {
                    return true;
                }
                let turn = self.game.said();
                self.press(if self.find("Win").is_some() { "Win" } else { "End turn" });
                assert_ne!(self.game.said(), turn, "the end of a turn is said");
            }
            false
        }
    }

    #[test]
    fn level_3_is_won_with_keys_alone() {
        assert!(Blind::new(Game::level(&campaign()[2], false), true).wins("Fingal"));
    }

    #[test]
    fn level_3_is_won_with_nothing_but_names() {
        assert!(Blind::new(Game::level(&campaign()[2], false), false).wins("Fingal"));
    }

    #[test]
    fn the_first_planet_is_won_with_the_keyboard() {
        let desktop = Screen { width: 1440, height: 900, density: 1.0, covered: [0.0; 4] };
        for screen in [PHONE, desktop] {
            assert!(Blind::on(screen, Game::level(&planets()[0], false), true).wins("First steps"));
        }
    }

    /// Raised twice, and both taken back.
    #[test]
    fn towers_are_built_and_undone_with_keys_and_names() {
        for keys in [true, false] {
            let mut blind = Blind::new(Game::scene("build").unwrap(), keys);
            blind.press("land, yours, chosen");
            blind.press("land, yours, can build");
            blind.press("Tower");
            blind.press("tower, can build");
            let said = blind.game.said();
            assert!(said.contains("\ntower, chosen, High tower 3 ore"), "{said}");
            assert!(blind.game.controls().iter().any(|control| control.name.ends_with("guarded")));
            blind.press("High tower");
            assert!(blind.find("tower, can build").is_none());
            blind.press("Undo");
            blind.press("Undo");
            assert!(blind.find("tower").is_none() && blind.find("land, yours, can build").is_some());
        }
    }

    #[test]
    fn with_less_motion_every_scene_comes_to_rest() {
        for name in crate::scenes() {
            let mut game = Game::scene(name).unwrap();
            game.input(Input::Still(true));
            game.input(Input::Screen(PHONE));
            let rests = (0..100).any(|_| game.frame(0.1).next.is_none());
            assert!(rests, "{name}");
        }
    }
}
