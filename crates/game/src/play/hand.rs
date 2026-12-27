//! The hand of the player: tap, choose, act. It knows what a tap means, and nothing of the picture.

use planet::build::marks::Marks;
use rules::{
    Command, Cover, Event, Forecast, Level, Purchase, Side, Skill, State, TileId, apply, campaign, forecast,
};

use super::Play;
use super::hud::{Chosen, Press, View, Way};
use crate::match_::{Match, PLAYER, Ways, knows};
use crate::scenes::Scene;

#[derive(Default)]
pub(crate) struct Hand {
    /// A rival's unit too: then it only shows where it can go.
    pub chosen: Option<Chosen>,
    /// The column in hand while its tile is still looked for.
    pub buying: Option<Purchase>,
    /// The tile the keys are on.
    pub focus: Option<TileId>,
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

impl Hand {
    pub fn view<'a>(&self, game: &'a Match) -> View<'a> {
        let own = |chosen: &Chosen| {
            let (Chosen::Unit(at) | Chosen::Tile(at)) = *chosen;
            game.state().tiles[at].side == Some(PLAYER)
        };
        View { game, chosen: self.chosen.filter(own), buying: self.buying, way: Way::Open }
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

    /// Where the column in hand may stand, for a base.
    fn places(&self, game: &Match, what: Purchase) -> Vec<TileId> {
        let base = self.tile().filter(|at| game.state().tiles[*at].cover == Cover::Base);
        let holding = base.and_then(|at| game.answers().holding(at));
        let fits = |at: &TileId| apply(game.state(), command(what, *at)).is_ok();
        holding.map_or(Vec::new(), |h| h.realm.tiles.iter().copied().filter(fits).collect())
    }

    /// The state with this bought. On the chosen tile, or for a base on any tile that fits.
    pub fn bought(&self, game: &Match, what: Purchase) -> Option<State> {
        let at = self.places(game, what).first().copied();
        let on_base = at.and_then(|at| Some(apply(game.state(), command(what, at)).ok()?.0));
        on_base.or_else(|| self.ghost(game, what))
    }

    /// The state with this on the chosen tile, as long as the tile is not a base.
    pub fn ghost(&self, game: &Match, what: Purchase) -> Option<State> {
        let at = self.tile().filter(|at| game.state().tiles[*at].cover != Cover::Base)?;
        Some(apply(game.state(), command(what, at)).ok()?.0)
    }

    /// Where a tap does something, for the keys.
    pub fn stops(&self, game: &Match) -> Vec<TileId> {
        let useful = &game.answers().useful;
        match (self.unit(game), self.buying) {
            (Some((_, PLAYER, ways)), _) => [&ways.fight[..], &ways.claim, &walk(game, ways)].concat(),
            (_, Some(what)) => self.places(game, what),
            _ if self.chosen.is_none() => [&useful.units[..], &useful.bases].concat(),
            _ => Vec::new(),
        }
    }

    pub fn marks(&self, game: &Match) -> Marks {
        let mut marks = Marks { side: PLAYER as u8 + 1, ..Marks::default() };
        match self.chosen {
            Some(Chosen::Unit(at)) => {
                marks.chosen = Some(at);
                if let Some((_, side, ways)) = self.unit(game) {
                    marks.side = side as u8 + 1;
                    if side == PLAYER {
                        marks.rings.clone_from(&ways.claim);
                        marks.hits.clone_from(&ways.fight);
                        marks.guarded = ways.closed.iter().map(|(at, _)| *at).collect();
                        marks.stones = walk(game, ways);
                    } else {
                        marks.theirs = [&ways.claim[..], &ways.fight, &walk(game, ways)].concat();
                    }
                }
            }
            Some(Chosen::Tile(at)) => {
                marks.chosen = Some(at);
                marks.realm = game.answers().holding(at).map_or(Vec::new(), |h| h.realm.tiles.clone());
                marks.rings = self.buying.map_or(Vec::new(), |what| self.places(game, what));
            }
            None => {}
        }
        marks.chosen = self.focus.or(marks.chosen);
        marks
    }

    /// A tap on a tile, or on the sky. What it does, if it does something.
    pub fn tap(&mut self, game: &Match, tile: Option<TileId>) -> Option<Command> {
        let Some(at) = tile else {
            *self = Hand::default();
            return None;
        };
        if let Some(what) = self.buying.take()
            && self.places(game, what).contains(&at)
        {
            if what == Purchase::Unit {
                // Who buys a unit moves it next.
                self.chosen = Some(Chosen::Unit(at));
            }
            return Some(command(what, at));
        }
        if let Some((from, PLAYER, _)) = self.unit(game)
            && self.stops(game).contains(&at)
        {
            *self = Hand::default();
            return Some(Command::Move { from, to: at });
        }
        let (before, tile) = (self.chosen, &game.state().tiles[at]);
        let own = tile.side == Some(PLAYER) && builds(game);
        let again = game.state().learnt[PLAYER as usize].contains(&Skill::Again);
        // On a base that a unit stands on the second tap is for the base.
        self.chosen = match before {
            // The unit that was just bought there comes first.
            Some(Chosen::Tile(last)) if last == at => {
                game.answers().useful.units.contains(&at).then_some(Chosen::Unit(at))
            }
            Some(Chosen::Unit(last)) if last == at => {
                (own && tile.cover == Cover::Base).then_some(Chosen::Tile(at))
            }
            // A unit that is done has nothing to show there, unless it may move again.
            _ if own && tile.cover == Cover::Base && tile.unit.is_some_and(|unit| unit.acted) && !again => {
                Some(Chosen::Tile(at))
            }
            _ if tile.unit.is_some() => Some(Chosen::Unit(at)),
            _ => own.then_some(Chosen::Tile(at)),
        };
        None
    }

    /// A tap on a column. For a base it stays in hand until its tile is found.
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

    /// The units that go dark with the end of this turn and the drills that stand still, with what is in hand or under
    /// the finger already done.
    pub fn starved(&self, game: &Match, pressed: Option<Press>) -> [Vec<TileId>; 2] {
        let next = match pressed {
            Some(Press::Again(at)) => apply(game.state(), Command::Again(at)).ok().map(|(next, _)| next),
            Some(Press::Buy(what)) => self.bought(game, what),
            _ => self.buying.and_then(|what| self.bought(game, what)),
        };
        let Some(next) = next else {
            return [game.answers().dark.clone(), game.answers().idle.clone()];
        };
        let Forecast { events, .. } = forecast(&next);
        let dark = |event: &Event| if let Event::Dark { at, .. } = event { Some(*at) } else { None };
        let idle = |event: &Event| if let Event::Idle { at, .. } = event { Some(*at) } else { None };
        [events.iter().filter_map(dark).collect(), events.iter().filter_map(idle).collect()]
    }
}

/// Own tiles a tap sends a unit to. Not the base: whoever taps it wants to buy, and there the unit would be out of sight.
fn walk(game: &Match, ways: &Ways) -> Vec<TileId> {
    let base = |at: &TileId| game.state().tiles[*at].cover == Cover::Base;
    ways.walk.iter().copied().filter(|at| !(builds(game) && base(at))).collect()
}

/// Whether the level has anything to put on a tile.
fn builds(game: &Match) -> bool {
    let things = [Purchase::Unit, Purchase::Panels, Purchase::Drill];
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

pub(crate) const SCENES: &[Scene] = &[
    ("turn", || scene(&format!("{RED}\npanels 41"), 3, false, Hand::default())),
    ("unit", || scene(RED, 5, true, chosen(Chosen::Unit(38)))),
    ("fight", || scene(RED, 5, true, chosen(Chosen::Unit(63)))),
    ("dear", || scene(RED, 1, false, chosen(Chosen::Tile(40)))),
    ("done", || scene("red 6 38-42 63\nred rank1 38! 39!\nred rank2 63!", 2, true, Hand::default())),
    ("build", || {
        // The third unit is cut off: here a unit costs 3.
        let red = "red 6 34 38 40-42 63 73\nred rank1 34! 38\nred rank2 63";
        scene(red, 5, true, Hand { buying: Some(Purchase::Panels), ..chosen(Chosen::Tile(73)) })
    }),
];

#[cfg(test)]
mod tests {
    use rules::needs;

    use super::*;

    #[test]
    fn a_unit_tells_claims_hits_and_what_is_closed_apart() {
        let first = land(&format!("{RED}\nstore 40 5 7"));
        let game = Match::start(&Level { first, ..campaign().swap_remove(10) });
        let state = game.state();
        let marks = |at| chosen(Chosen::Unit(at)).marks(&game);
        let blue = |at: &TileId| state.tiles[*at].side == Some(Side::Blue);
        let strong = marks(63);
        assert!(!strong.hits.is_empty() && strong.hits.iter().all(blue));
        assert!(!strong.rings.is_empty() && !strong.rings.iter().any(|at| strong.hits.contains(at)));
        let weak = marks(38);
        assert!(!weak.guarded.is_empty());
        assert!(weak.guarded.iter().all(|at| needs(state, *at, PLAYER).is_some()));
        assert!(weak.theirs.is_empty());
        let his = marks(87);
        assert!(!his.theirs.is_empty() && his.side == Side::Blue as u8 + 1);
        assert!([his.rings, his.hits, his.guarded, his.stones].concat().is_empty());
    }
}
