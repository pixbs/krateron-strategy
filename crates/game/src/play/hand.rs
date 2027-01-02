//! The hand of the player: tap, choose, act. It knows what a tap means, and nothing of the picture.

use planet::build::marks::Marks;
use rules::{
    Command, Cover, Event, Forecast, Level, Purchase, Rank, Side, State, Tile, TileId, apply, beside,
    campaign, forecast, guard, needs, neighbours,
};

use super::Play;
use super::hud::{Chosen, MOST, Press, View, Way};
use crate::match_::{Match, PLAYER, Ways, colour, knows};
use crate::scenes::Scene;

#[derive(Default)]
pub(crate) struct Hand {
    /// A rival's unit too: then it only shows where it can go.
    pub chosen: Option<Chosen>,
    /// The key in hand while its tile is still looked for.
    pub buying: Option<Purchase>,
    /// The tile the keys are on.
    pub focus: Option<TileId>,
    /// The tile whose key is under the finger or the pointer.
    pub named: Option<TileId>,
    /// The tile under the finger or the pointer, if what is chosen can go there.
    pub aim: Option<TileId>,
}

fn command(what: Purchase, at: TileId) -> Command {
    match what {
        Purchase::Unit => Command::Unit(at),
        Purchase::Rank2 | Purchase::Rank3 => Command::Rank(at),
        Purchase::Panels => Command::Panels(at),
        Purchase::Drill => Command::Drill(at),
        Purchase::Tower => Command::Tower(at),
        Purchase::High => Command::High(at),
    }
}

/// What this tile sells, each in its place for ever: `docs/interface.md`, "Zones". No tower under a unit.
pub(crate) fn sells(tile: &Tile) -> [Option<Purchase>; 3] {
    match tile.cover {
        Cover::Base => [Some(Purchase::Unit), None, None],
        Cover::Empty if tile.unit.is_some() => [None, Some(Purchase::Panels), Some(Purchase::Drill)],
        Cover::Empty => [Some(Purchase::Tower), Some(Purchase::Panels), Some(Purchase::Drill)],
        Cover::Tower => [Some(Purchase::High), None, None],
        Cover::Panels | Cover::Drill | Cover::Spires | Cover::High => [None; 3],
    }
}

/// Whether the store has the ore for something that this own tile sells.
pub(crate) fn pays(game: &Match, at: TileId) -> bool {
    let state = game.state();
    let Some(holding) = game.answers().holding(at) else { return false };
    let ore = holding.realm.base.and_then(|base| state.stores.get(&base)).map_or(0, |store| store.ore);
    let sells = sells(&state.tiles[at]);
    holding.prices.iter().any(|(what, price)| sells.contains(&Some(*what)) && *price <= ore)
}

impl Hand {
    pub fn view<'a>(&self, game: &'a Match) -> View<'a> {
        View {
            game,
            chosen: self.chosen,
            buying: self.buying,
            way: Way::Open,
            kept: [None; MOST],
            leads: [None; 2],
        }
    }

    /// The chosen unit, whose it is and where it can go.
    pub fn unit<'a>(&self, game: &'a Match) -> Option<(TileId, Side, &'a Ways)> {
        let Some(Chosen::Unit(at)) = self.chosen else { return None };
        Some((at, game.state().tiles[at].unit?.side, game.answers().ways(at)?))
    }

    /// The chosen base or empty tile.
    fn tile(&self) -> Option<TileId> {
        if let Some(Chosen::Tile(at)) = self.chosen { Some(at) } else { None }
    }

    /// Where the thing in hand may stand, for a base.
    fn places(&self, game: &Match, what: Purchase) -> Vec<TileId> {
        let base = self.tile().filter(|at| game.state().tiles[*at].cover == Cover::Base);
        let holding = base.and_then(|at| game.answers().holding(at));
        let Some(holding) = holding else { return Vec::new() };
        let fits = |at: &TileId| apply(game.state(), self.order(game, what, *at)).is_ok();
        let beyond = if what == Purchase::Unit { beside(game.state(), &holding.realm) } else { Vec::new() };
        holding.realm.tiles.iter().copied().chain(beyond).filter(fits).collect()
    }

    /// The command that buys this for the tile. Land that is not the own is paid by the chosen base.
    fn order(&self, game: &Match, what: Purchase, at: TileId) -> Command {
        match self.tile() {
            Some(base) if what == Purchase::Unit && game.state().tiles[at].side != Some(PLAYER) => {
                Command::Beyond { base, at }
            }
            _ => command(what, at),
        }
    }

    /// What a tap on one of these tiles buys. A base offers its unit at once.
    fn offers(&self, game: &Match) -> (Purchase, Vec<TileId>) {
        let what = self.buying.unwrap_or(Purchase::Unit);
        (what, self.places(game, what))
    }

    /// The state with this bought. On the chosen tile, or for a base on any tile that fits.
    pub fn bought(&self, game: &Match, what: Purchase) -> Option<State> {
        let places = self.places(game, what);
        let own = |at: &&TileId| game.state().tiles[**at].side == Some(PLAYER);
        let aim = self.aim.as_ref().filter(|at| places.contains(at));
        // New land feeds the unit, own land may not.
        let tries = match aim {
            Some(at) => [Some(at), None],
            None => [places.iter().find(own), places.iter().find(|at| !own(at))],
        };
        let next = tries
            .into_iter()
            .flatten()
            .filter_map(|at| apply(game.state(), self.order(game, what, *at)).ok());
        let dark = |state: &State| {
            forecast(state).events.iter().filter(|event| matches!(event, Event::Dark { .. })).count()
        };
        next.map(|(next, _)| next).min_by_key(dark).or_else(|| self.ghost(game, what))
    }

    /// The state with this on the chosen tile, as long as the tile is not a base.
    pub fn ghost(&self, game: &Match, what: Purchase) -> Option<State> {
        let at = self.tile().filter(|at| game.state().tiles[*at].cover != Cover::Base)?;
        Some(apply(game.state(), command(what, at)).ok()?.0)
    }

    /// The own tiles that the chosen tower guards, or the one that is wanted on the chosen tile, and the rank each asks for.
    pub fn guards(&self, game: &Match, wanted: Option<Purchase>) -> Vec<(TileId, Option<Rank>)> {
        let Some(at) = self.tile() else { return Vec::new() };
        let wanted = wanted.filter(|what| matches!(what, Purchase::Tower | Purchase::High));
        let with = wanted.and_then(|what| self.ghost(game, what));
        let state = with.as_ref().unwrap_or(game.state());
        if guard(state, at, PLAYER).is_none() {
            return Vec::new();
        }
        let own = |at: &TileId| state.tiles[*at].side == Some(PLAYER);
        let tiles = neighbours(state.n, at).iter().copied().filter(own).chain([at]);
        // The rival who gets in most easily counts: with Ram a tower stops less.
        let rivals = || state.sides.iter().copied().filter(|side| *side != PLAYER).chain([Side::Blue]);
        tiles.map(|at| (at, rivals().filter_map(|side| needs(state, at, side)).min())).collect()
    }

    /// Where a tap does something, for the keys.
    pub fn stops(&self, game: &Match) -> Vec<TileId> {
        let useful = &game.answers().useful;
        match self.unit(game) {
            Some((_, PLAYER, ways)) => [&ways.fight[..], &ways.claim, &ways.walk].concat(),
            _ if self.chosen.is_none() => [&useful.units[..], &useful.bases].concat(),
            _ => self.offers(game).1,
        }
    }

    /// This tile, if a tap on it sends or buys what is chosen.
    pub fn aims(&self, game: &Match, tile: Option<TileId>) -> Option<TileId> {
        tile.filter(|at| self.chosen.is_some() && self.stops(game).contains(at))
    }

    pub fn marks(&self, game: &Match) -> Marks {
        let named = self.focus.or(self.named);
        let mut marks = Marks { side: colour(game.state(), PLAYER) + 1, named, ..Marks::default() };
        match self.chosen {
            Some(Chosen::Unit(at)) => {
                marks.chosen = Some(at);
                if let Some((_, side, ways)) = self.unit(game) {
                    marks.side = colour(game.state(), side) + 1;
                    marks.reach = [&ways.claim[..], &ways.fight, &ways.walk].concat();
                }
            }
            Some(Chosen::Tile(at)) => {
                marks.chosen = Some(at);
                let guards = self.guards(game, self.buying);
                marks.reach = if guards.is_empty() {
                    self.offers(game).1
                } else {
                    guards.into_iter().map(|(at, _)| at).collect()
                };
            }
            None => {}
        }
        marks.aim = self.aim;
        marks
    }

    /// A tap on a tile, or on the sky. What it does, if it does something.
    pub fn tap(&mut self, game: &Match, tile: Option<TileId>) -> Option<Command> {
        let Some(at) = tile else {
            *self = Hand::default();
            return None;
        };
        let (what, places) = self.offers(game);
        self.buying = None;
        if places.contains(&at) {
            let command = self.order(game, what, at);
            if what == Purchase::Unit {
                // Who buys a unit moves it next, if it still can.
                let new = apply(game.state(), command).ok().and_then(|(next, _)| next.tiles[at].unit);
                self.chosen = new.filter(|unit| !unit.acted).map(|_| Chosen::Unit(at));
                self.aim = None;
            }
            return Some(command);
        }
        if let Some((from, PLAYER, _)) = self.unit(game)
            && self.stops(game).contains(&at)
        {
            *self = Hand::default();
            return Some(Command::Move { from, to: at });
        }
        let (before, tile) = (self.chosen, &game.state().tiles[at]);
        let own = tile.side == Some(PLAYER) && builds(game);
        // Where a unit stands the second tap is for the tile, if that sells something.
        self.chosen = match before {
            // The unit that was just bought there comes first.
            Some(Chosen::Tile(last)) if last == at => {
                game.answers().useful.units.contains(&at).then_some(Chosen::Unit(at))
            }
            Some(Chosen::Unit(last)) if last == at => {
                let known = |what: &Purchase| knows(game.state(), *what);
                (own && sells(tile).iter().flatten().any(known)).then_some(Chosen::Tile(at))
            }
            _ if tile.unit.is_some() => Some(Chosen::Unit(at)),
            _ => own.then_some(Chosen::Tile(at)),
        };
        None
    }

    /// A tap on a key. For a base it stays in hand until its tile is found.
    pub fn buy(&mut self, game: &Match, what: Purchase) -> Option<Command> {
        let (Chosen::Unit(at) | Chosen::Tile(at)) = self.chosen?;
        if self.tile().is_some() && game.state().tiles[at].cover == Cover::Base {
            self.buying = if self.buying == Some(what) { None } else { Some(what) };
            return None;
        }
        *self = Hand::default();
        Some(command(what, at))
    }

    /// To something that is still ready.
    pub fn go(&mut self, game: &Match, at: TileId) {
        let ready = game.answers().useful.units.contains(&at);
        let chosen = if ready { Chosen::Unit(at) } else { Chosen::Tile(at) };
        *self = Hand { chosen: Some(chosen), ..Hand::default() };
    }

    /// The state with what is in hand or under the finger already done.
    pub fn done(&self, game: &Match, pressed: Option<Press>) -> Option<State> {
        match pressed {
            Some(Press::Again(at)) => apply(game.state(), Command::Again(at)).ok().map(|(next, _)| next),
            Some(Press::Barter(at)) => apply(game.state(), Command::Barter(at)).ok().map(|(next, _)| next),
            Some(Press::Buy(what)) => self.bought(game, what),
            _ => self.buying.and_then(|what| self.bought(game, what)),
        }
    }

    /// The units that go dark with the end of this turn and the drills that stand still, with that done.
    pub fn starved(&self, game: &Match, pressed: Option<Press>) -> [Vec<TileId>; 2] {
        let Some(next) = self.done(game, pressed) else {
            return [game.answers().dark.clone(), game.answers().idle.clone()];
        };
        let Forecast { events, .. } = forecast(&next);
        let dark = |event: &Event| if let Event::Dark { at, .. } = event { Some(*at) } else { None };
        let idle = |event: &Event| if let Event::Idle { at, .. } = event { Some(*at) } else { None };
        [events.iter().filter_map(dark).collect(), events.iter().filter_map(idle).collect()]
    }
}

/// Whether the level has anything to put on a tile.
fn builds(game: &Match) -> bool {
    let things = [Purchase::Unit, Purchase::Tower, Purchase::High, Purchase::Panels, Purchase::Drill];
    things.iter().any(|what| knows(game.state(), *what))
}

/// The land of the pictures in `docs/interface`: red with a base, a drill and panels against blue.
const LAND: &str = "planet 3\nland 2 3 5 6 8 15 33-42 63 65 66 68 73 87 88\nsides red blue\nspires 15 66\n\
    blue 35 36 68 87\nbase 35\ndrill 68\npanels 36\nblue rank1 87";

/// This land with what red has on it.
pub(crate) fn land(red: &str) -> State {
    let (red, store) = red.rsplit_once('\n').expect("the store is the last line");
    let text = format!("{LAND}\n{red}\nbase 40\ndrill 6\npanels 42\n{store}");
    text.parse().expect("a scene has a state that can be read")
}

/// `bought`: panels that were bought on tile 41 just now, so there is something to undo.
pub(crate) fn scene(red: &str, ore: i32, bought: bool, hand: Hand) -> Box<Play> {
    let first = land(&format!("{red}\nstore 40 {ore} 7"));
    let mut game = Match::start(&Level { first, ..campaign().swap_remove(10) });
    if bought {
        game.send(Command::Panels(41)).expect("a scene buys what it can pay");
    }
    Box::new(Play::holding(game, hand))
}

fn chosen(what: Chosen) -> Hand {
    Hand { chosen: Some(what), ..Hand::default() }
}

pub(crate) const RED: &str = "red 6 38-42 63\nred rank1 38 39!\nred rank2 63";

const TOWERS: &str = "allow unit rank2 rank3 panels drill tower high\n\
    red 6 38-42 63 73\nred rank1 38 41!\nred rank2 63";

/// A high tower of blue, and what else it has.
fn before_towers(blue: &str, hand: Hand) -> Box<Play> {
    let red = format!(
        "allow unit rank2 rank3 panels drill tower high\n\
         red 6 38 40-42 63\nblue 37\nred rank1 38 41!\nred rank2 63\nhigh 37\n{blue}"
    );
    scene(&red, 5, true, hand)
}

pub(crate) const SCENES: &[Scene] = &[
    ("turn", || scene(&format!("{RED}\npanels 41"), 3, false, Hand::default())),
    ("unit", || scene(RED, 5, true, chosen(Chosen::Unit(38)))),
    ("fight", || scene(RED, 5, true, chosen(Chosen::Unit(63)))),
    // A rival's unit as strong as the own one beside it.
    ("equal", || {
        scene("red 6 38-42 63\nblue 37\nred rank2 38\nblue rank2 37", 5, false, chosen(Chosen::Unit(37)))
    }),
    // The same one, taken by rank 2, but too far from it.
    ("reach", || scene("red 6 38-42 63\nred rank2 41\nblue rank1 68", 5, false, chosen(Chosen::Unit(68)))),
    ("dear", || scene(RED, 1, false, chosen(Chosen::Tile(40)))),
    // An own empty tile, own spires and nobody's land.
    ("base", || {
        let red = "red 6 38-42 63 73\nspires 41\nred rank1 38 39!\nred rank2 63";
        scene(red, 9, false, chosen(Chosen::Tile(40)))
    }),
    // Beside blue: his bare land and his panels are open, his unit and what his tower guards are not.
    ("base-rival", || {
        let red = "red 6 37-42\nblue 63 65 88\ntower 65\nred rank1 38!";
        scene(red, 9, false, chosen(Chosen::Tile(40)))
    }),
    // The land is cut: two bases, each with its own ore.
    ("bases", || {
        scene(
            "red 6 8 37 39 40 42 63 65 73\nred rank1 37 39\nred rank2 63\nbase 73\nstore 73 6 5",
            15,
            false,
            Hand::default(),
        )
    }),
    ("done", || scene("red 6 38-42 63\nred rank1 38! 39!\nred rank2 63!", 2, true, Hand::default())),
    ("build", || scene(TOWERS, 9, true, chosen(Chosen::Tile(39)))),
    // The key is held: the ghost stands there, and over each tile what a rival would need.
    ("tower", || scene(TOWERS, 9, true, Hand { buying: Some(Purchase::Tower), ..chosen(Chosen::Tile(39)) })),
    ("own-tower", || scene(&format!("{TOWERS}\ntower 39"), 9, true, chosen(Chosen::Tile(39)))),
    // Rank 1 before a high tower and a tower. Between it and the cut off land lies a tile that joins them.
    ("guarded", || before_towers("tower 87\nstore 35 5 7", chosen(Chosen::Unit(38)))),
    // The same high tower without energy.
    ("guarded-out", || before_towers("store 35 5 0", Hand::default())),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_own_base_and_towers_are_dark_while_a_unit_is_chosen() {
        let game = Match::start(&Level {
            first: land("red 6 38-42 63\nred rank1 38\ntower 41\nstore 40 9 7"),
            ..campaign().swap_remove(10)
        });
        let ways = game.answers().ways(38).unwrap();
        assert!(ways.closed.iter().all(|(at, _)| ![40, 41].contains(at)), "no lock stands there");
        let marks = chosen(Chosen::Unit(38)).marks(&game);
        assert!(marks.reach.contains(&39) && ![40, 41].iter().any(|at| marks.reach.contains(at)));
    }

    #[test]
    fn what_is_closed_is_marked_beyond_the_own_land() {
        let first = land("red 6 38-42 63\nred rank1 38! 41\nred rank2 63");
        let game = Match::start(&Level { first, ..campaign().swap_remove(10) });
        let closed: Vec<_> = game.answers().ways(41).unwrap().closed.iter().map(|(at, _)| *at).collect();
        assert!(closed.iter().any(|at| !neighbours(game.state().n, 41).contains(at)), "{closed:?}");
        let reach = chosen(Chosen::Unit(41)).marks(&game).reach;
        assert!(!reach.is_empty() && !closed.iter().any(|at| reach.contains(at)), "{reach:?}");
    }

    #[test]
    fn a_base_sells_with_two_taps_but_not_on_itself() {
        let first = land("red 6 38-42 63\nred rank1 38! 39!\nred rank2 63!\nstore 40 9 7");
        let game = Match::start(&Level { first, ..campaign().swap_remove(10) });
        let mut hand = Hand::default();
        assert_eq!((hand.tap(&game, Some(40)), hand.tap(&game, Some(40))), (None, None));
        assert!(hand.chosen.is_none());
        hand.tap(&game, Some(40));
        assert_eq!(hand.marks(&game).reach, hand.stops(&game));
        assert!(!hand.stops(&game).contains(&40));
        assert_eq!(hand.tap(&game, Some(41)), Some(Command::Unit(41)));
        assert_eq!(hand.chosen, Some(Chosen::Unit(41)));
        hand.go(&game, 40);
        assert_eq!(hand.buy(&game, Purchase::Unit), None);
        assert!(!hand.stops(&game).contains(&40));
        assert_eq!((hand.tap(&game, Some(40)), hand.chosen), (None, None));
    }

    #[test]
    fn a_base_sells_onto_land_of_a_rival_that_rank_1_may_enter() {
        let first = land("red 6 37-42\nblue 63 65 88\ntower 65\nred rank1 38!\nstore 40 9 7");
        let game = Match::start(&Level { first, ..campaign().swap_remove(10) });
        let mut hand = chosen(Chosen::Tile(40));
        let places = hand.stops(&game);
        assert!([36, 88].iter().all(|at| places.contains(at)), "panels and bare land: {places:?}");
        assert!(![63, 87].iter().any(|at| places.contains(at)), "guarded, and a unit: {places:?}");
        let targets =
            crate::play::signs::signs(&game, &hand, None).into_iter().filter(|sign| sign.name == "target");
        assert_eq!(targets.map(|sign| sign.at).collect::<Vec<_>>(), [36]);
        assert_eq!(hand.tap(&game, Some(88)), Some(Command::Beyond { base: 40, at: 88 }));
        assert_eq!(hand.chosen, None);
    }

    #[test]
    fn a_base_sells_onto_new_land_even_when_its_own_is_full() {
        let first = land("red 6 38-41\nspires 37\nred rank1 6! 38! 39! 40! 41!\nstore 40 9 0");
        let game = Match::start(&Level { first, ..campaign().swap_remove(10) });
        let state = game.state();
        assert!(game.answers().useful.bases.contains(&40), "new land feeds its unit");
        let mut hand = chosen(Chosen::Tile(40));
        let places = hand.stops(&game);
        assert!(
            places.contains(&37) && places.iter().all(|at| state.tiles[*at].side != Some(PLAYER)),
            "{places:?}"
        );
        assert_eq!(hand.marks(&game).reach, places);
        // It has moved, so nothing is in hand, where spires stood too.
        let snow = places.iter().copied().find(|at| state.tiles[*at].cover == Cover::Empty).unwrap();
        assert_eq!(hand.tap(&game, Some(snow)), Some(Command::Beyond { base: 40, at: snow }));
        assert_eq!(hand.chosen, None);
        hand = chosen(Chosen::Tile(40));
        assert_eq!(hand.tap(&game, Some(37)), Some(Command::Beyond { base: 40, at: 37 }));
        assert_eq!(hand.chosen, None);
    }

    #[test]
    fn what_a_unit_can_reach_is_marked_and_nothing_else() {
        let first = land(&format!("{RED}\nstore 40 5 7"));
        let game = Match::start(&Level { first, ..campaign().swap_remove(10) });
        let state = game.state();
        let marks = |at| chosen(Chosen::Unit(at)).marks(&game);
        for at in [38, 63, 87] {
            let (marks, unit) = (marks(at), state.tiles[at].unit.unwrap());
            let ways = game.answers().ways(at).unwrap();
            let base = |at: &&TileId| state.tiles[**at].cover == Cover::Base;
            let mut all: Vec<_> = ways.claim.iter().chain(&ways.fight).copied().collect();
            all.extend(ways.walk.iter().filter(|at| !base(at)));
            assert_eq!(marks.reach, all);
            assert!(!all.is_empty() && !ways.closed.iter().any(|(closed, _)| all.contains(closed)));
            assert_eq!((marks.chosen, marks.side), (Some(at), unit.side as u8 + 1));
        }
        let hand = Hand { aim: Some(1), ..chosen(Chosen::Unit(38)) };
        assert_eq!(hand.aims(&game, Some(38)), None);
        let to = game.answers().ways(38).unwrap().claim[0];
        assert_eq!((hand.aims(&game, Some(to)), Hand::default().aims(&game, Some(to))), (Some(to), None));
    }
}
