//! Where a skill counts: what the planet shows while its pipe is in hand. And the scenes of the five new things.

use kit::Picture;
use rules::{Command, Cover, Level, Skill, State, TileId, campaign, needs, reach, realm};

use super::Play;
use super::hand::{self, RED};
use super::hud::Chosen;
use super::signs::{Sign, rank};
use crate::match_::{Match, PLAYER};
use crate::place::{Frame, Place, Shared};
use crate::scenes::Scene;
use crate::{Control, Input};

/// The same match, with this skill or without it.
fn with(state: &State, skill: Skill, has: bool) -> State {
    let mut state = state.clone();
    let learnt = &mut state.learnt[PLAYER as usize];
    learnt.retain(|known| *known != skill);
    learnt.extend(has.then_some(skill));
    state
}

fn units(state: &State) -> impl Iterator<Item = TileId> {
    let own = |at: &TileId| state.tiles[*at].unit.is_some_and(|unit| unit.side == PLAYER);
    (0..state.tiles.len()).filter(own)
}

/// Signs, none that calls: they are out.
pub(crate) fn signs(state: &State, skill: Skill) -> Vec<Sign> {
    let own = |at: &TileId| state.tiles[*at].side == Some(PLAYER);
    match skill {
        Skill::Guard => {
            let Some(&rival) = state.sides.iter().find(|side| **side != PLAYER) else { return Vec::new() };
            let (guarded, open) = (with(state, skill, true), with(state, skill, false));
            let closed = |at: TileId| {
                let needed = needs(&guarded, at, rival)?;
                (Some(needed) > needs(&open, at, rival)).then(|| Sign::out(at, rank(needed)))
            };
            (0..state.tiles.len()).filter(own).filter_map(closed).collect()
        }
        Skill::Again => {
            let done = |at: &TileId| {
                let acted = state.tiles[*at].unit.is_some_and(|unit| unit.acted);
                acted && realm(state, *at).is_some_and(|realm| realm.base.is_some())
            };
            units(state).filter(done).map(|at| Sign::out(at, "lamp")).collect()
        }
        Skill::Harvest => {
            let spires = |at: &TileId| state.tiles[*at].cover == Cover::Spires;
            all(units(state).flat_map(|unit| reach(state, unit)).filter(spires))
                .into_iter()
                .map(|at| Sign::out(at, "ore"))
                .collect()
        }
        Skill::Deep => {
            let drill = |at: &TileId| own(at) && state.tiles[*at].cover == Cover::Drill;
            (0..state.tiles.len()).filter(drill).map(|at| Sign::out(at, "ore")).collect()
        }
        _ => Vec::new(),
    }
}

/// Stones on the shores that only Crossing reaches.
pub(crate) fn stones(state: &State, skill: Skill) -> Vec<TileId> {
    if skill != Skill::Crossing {
        return Vec::new();
    }
    let (over, on_foot) = (with(state, skill, true), with(state, skill, false));
    all(units(state).flat_map(|unit| {
        let near = reach(&on_foot, unit);
        reach(&over, unit).into_iter().filter(move |at| !near.contains(at))
    }))
}

/// Each tile once.
fn all(tiles: impl Iterator<Item = TileId>) -> Vec<TileId> {
    let mut tiles: Vec<TileId> = tiles.collect();
    tiles.sort_unstable();
    tiles.dedup();
    tiles
}

const SKILLS: &str = "skills rank2 guard rank3 panels crossing again drill harvest deep";

/// Red at the shore of a bay, one tile of water before more land.
const BAY: &str = "land 45-47\nred 6 40-42 88\nred rank1 88";

/// A match, and what is done in it with the first picture.
struct Done {
    play: Play,
    command: Option<Command>,
}

impl Place for Done {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        self.play.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        if let Some(command) = self.command.take() {
            self.play.frame(shared, 0.0, picture);
            self.play.act(shared, Some(command));
        }
        self.play.frame(shared, seconds, picture)
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.play.controls(shared)
    }
}

/// The land of the pictures with all nine skills in it. `more`: the lines of what stands there, the store the last.
fn scene(more: &str, chosen: Option<TileId>) -> Play {
    let first = hand::land(&format!("{SKILLS}\n{more}"));
    let mut play = Play::scene(Match::start(&Level { first, ..campaign().swap_remove(10) }));
    play.hand.chosen = chosen.map(Chosen::Unit);
    play
}

/// A unit that is done, after panels were bought.
fn again(more: &str) -> Play {
    let first = hand::land(&format!("{SKILLS}\n{RED}\nlearnt red rank2 panels crossing again drill\n{more}"));
    let mut game = Match::start(&Level { first, ..campaign().swap_remove(10) });
    game.send(Command::Panels(41)).expect("a scene buys what it can pay");
    let mut play = Play::scene(game);
    play.hand.chosen = Some(Chosen::Unit(39));
    play
}

pub(crate) const SCENES: &[Scene] = &[
    ("guard", || {
        Box::new(scene(
            &format!("{RED}\nblue 37\nlearnt red rank2\nlearnt blue rank2 guard\nstore 40 5 7"),
            Some(38),
        ))
    }),
    ("crossing", || Box::new(scene(&format!("{BAY}\nlearnt red panels crossing\nstore 40 5 7"), Some(88)))),
    ("again", || Box::new(again("store 40 5 7"))),
    ("again-dear", || Box::new(again("again 40 1\nstore 40 5 4"))),
    ("harvest", || {
        let play = scene(&format!("{RED}\nlearnt red drill harvest\nstore 40 3 7"), None);
        Box::new(Done { play, command: Some(Command::Move { from: 63, to: 66 }) })
    }),
];
#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use kit::column::signed;
    use planet::build::moving::Move;
    use rules::{Store, apply};

    use super::*;
    use crate::play::hud::{Press, Zones};
    use crate::play::motion::Motion;
    use crate::play::signs;
    use crate::play::tests::Table;

    fn table(play: Play) -> Table {
        let mut table = Table::new(1);
        table.play = play;
        table.wait();
        table
    }

    fn game(more: &str) -> Match {
        let first = hand::land(&format!("{SKILLS}\n{more}"));
        Match::start(&Level { first, ..campaign().swap_remove(10) })
    }

    fn unit(at: TileId) -> hand::Hand {
        hand::Hand { chosen: Some(Chosen::Unit(at)), ..hand::Hand::default() }
    }

    fn at(signs: &[Sign], name: &str) -> Vec<TileId> {
        let mut at: Vec<TileId> = signs.iter().filter(|sign| sign.name == name).map(|sign| sign.at).collect();
        at.sort_unstable();
        at
    }

    #[test]
    fn a_guard_shows_the_rank_it_asks_for() {
        for (learnt, closed) in [("rank2", vec![87]), ("rank2 guard", vec![37, 87])] {
            let game = game(&format!("{RED}\nblue 37\nlearnt blue {learnt}\nstore 40 5 7"));
            assert_eq!(at(&signs::signs(&game, &unit(38), None), "rank-2"), closed);
        }
        // Red guards 41 with its unit of rank 2 on 42: nothing of it is open to blue.
        let red = "red 6 38-42\nred rank2 42\nblue 88\nblue rank1 88";
        for (learnt, open) in [("rank2", true), ("rank2 guard", false)] {
            let game = game(&format!("{red}\nlearnt red {learnt}\nstore 40 5 7"));
            assert_eq!(unit(88).marks(&game).rings.contains(&41), open);
        }
    }

    #[test]
    fn a_unit_goes_over_the_water() {
        let game = game(&format!("{BAY}\nlearnt red panels crossing\nstore 40 5 7"));
        let rings = unit(88).marks(&game).rings;
        assert!([45, 46, 47].iter().all(|far| rings.contains(far)));
        for (from, way) in [(88, vec![88, 47]), (40, vec![40, 42, 88, 47])] {
            let mut before = game.state().clone();
            before.tiles[from].unit = before.tiles[88].unit.take();
            let (after, events) = apply(&before, Command::Move { from, to: 47 }).unwrap();
            let moves = Motion::new(&before, &after, &events, false).moves();
            let walk =
                moves.iter().find_map(|m| if let Move::Walk { way, .. } = m { Some(way) } else { None });
            assert_eq!((walk.unwrap().first(), walk.unwrap().last()), (way.first(), way.last()));
            assert_eq!(walk.unwrap().len(), way.len());
        }
        let mut table = table(scene(&format!("{BAY}\nlearnt red panels crossing\nstore 40 5 7"), Some(88)));
        table.tile(47);
        assert_eq!(table.game().state().tiles[47].side, Some(PLAYER));
    }

    #[test]
    fn a_unit_moves_again() {
        let mut table = table(again("store 40 5 7"));
        table.column("Move again");
        let state = table.game().state();
        assert!(!state.tiles[39].unit.unwrap().acted);
        assert_eq!(state.stores[&40], Store { ore: 3, energy: 4 });
        assert_eq!(table.play.hand.chosen, Some(Chosen::Unit(39)), "it can go at once");
        assert!(table.control("Move again").is_none() && table.control("Rank up").is_some());
        table.column("Undo");
        assert!(table.game().state().tiles[39].unit.unwrap().acted);

        let dear = self::table(again("again 40 1\nstore 40 5 4"));
        let zones = Zones::new(&dear.shared.screen);
        let tags = format!("{:?}", dear.play.hand.view(dear.game()).tags(&zones));
        assert!(dear.control("Move again").is_none());
        assert!(tags.contains(&format!("{:?}", signed(-2))), "{tags}");
    }

    #[test]
    fn who_goes_dark_for_a_second_move_is_seen_before() {
        let game = game(
            "red 38-42\nred rank2 39!\nred rank3 38 41\nred rank1 42\nlearnt red rank2 panels crossing again\nstore 40 5 3",
        );
        let dark = |pressed| at(&signs::signs(&game, &unit(39), pressed), "dark").len();
        assert!(dark(Some(Press::Again(39))) > dark(None));
    }

    #[test]
    fn a_harvest_hops_once_while_the_store_counts_up() {
        let command = Command::Move { from: 63, to: 66 };
        for (learnt, wanted) in [("drill harvest", vec![5]), ("drill", vec![])] {
            let game = game(&format!("{RED}\nlearnt red {learnt}\nstore 40 3 7"));
            let (after, events) = apply(game.state(), command).unwrap();
            let mut motion = Motion::new(game.state(), &after, &events, false);
            let (mut ups, mut seen) = (Vec::new(), Vec::new());
            while !motion.over() {
                ups.extend(motion.hops().iter().map(|(at, up)| (*at, *up)));
                seen.push(after.stores[&40].ore - motion.comes().map_or(0, |(_, ore)| ore));
                motion.step(1.0 / 12.0);
            }
            assert_eq!(ups.len(), wanted.iter().sum::<usize>());
            assert!(ups.iter().all(|(at, up)| *at == 66 && (0..=2).contains(up)));
            assert!(seen.is_sorted());
            assert_eq!((seen[0], after.stores[&40].ore), if wanted.is_empty() { (3, 3) } else { (3, 5) });
            assert!(motion.hops().is_empty() && motion.comes().is_none_or(|(_, ore)| ore == 0));
        }
    }

    #[test]
    fn a_drill_says_what_it_gives_now() {
        for (learnt, ore) in [("drill", "+2"), ("drill harvest deep", "+3")] {
            let mut play = scene(&format!("{RED}\nlearnt red {learnt}\nstore 40 9 7"), None);
            play.hand.chosen = Some(Chosen::Tile(41));
            let table = table(play);
            let tags =
                format!("{:?}", table.play.hand.view(table.game()).tags(&Zones::new(&table.shared.screen)));
            assert!(tags.contains(&format!("{ore:?}")), "{tags}");
        }
    }

    #[test]
    fn a_pipe_in_hand_hints_at_no_more_than_one_thing_more() {
        let state = |more: &str| game(&format!("{RED}\nland 69 70\n{more}\nstore 40 9 0")).state().clone();
        for skill in Skill::ALL {
            let state = state("learnt red drill");
            let (signs, stones) = (signs(&state, skill), stones(&state, skill));
            let kinds: BTreeSet<&str> = signs.iter().map(|sign| &sign.name[..3]).collect();
            // Over units there may be a lamp or the broken one, and no other sign stays.
            assert!(kinds.len() + usize::from(!stones.is_empty()) <= 1, "{skill:?}");
            let counts =
                matches!(skill, Skill::Guard | Skill::Crossing | Skill::Again | Skill::Harvest | Skill::Deep);
            assert_eq!(!signs.is_empty() || !stones.is_empty(), counts, "{skill:?}");
        }
        let state = state("");
        assert_eq!(at(&signs(&state, Skill::Again), "lamp"), [39]);
        assert_eq!(at(&signs(&state, Skill::Harvest), "ore"), [66]);
        assert_eq!(at(&signs(&state, Skill::Deep), "ore"), [6]);
        assert_eq!(stones(&state, Skill::Crossing), [69, 70]);
    }
}
