//! No person can ever take anything any more: R-VIC-07, R-VIC-08.

use crate::ask::{beside, needs};
use crate::board::neighbours;
use crate::midway::waits;
use crate::skill::{Skill, learnable};
use crate::state::{Cover, Goal, Purchase, Rank, Realm, Side, State, TileId, living, realms};
use crate::turn::{feeds, settle};

/// After so many turns the drills leave over the same again: `DRILL_EATS`.
const ROUND: u32 = 3;

/// So many rounds without a change are enough, and before the last of them it is said: R-VIC-08.
const PATIENCE: u32 = 10;

/// Who wins if no person can ever take a tile any more, and nobody else can or has for long. None while it is open: the
/// rival with the most tiles, however many red has. Where several people play, whoever has the most.
pub fn tie(state: &State) -> Option<Side> {
    let living = living(state);
    let is_person = |side: &Side| state.people.contains(side);
    let is_over = state.winner.is_some() || living.len() < 2 || !living.iter().any(is_person);
    if is_over || !matches!(state.goal, Goal::Land { .. }) || !shut_in(state) {
        return None;
    }
    let rivals = || living.iter().copied().filter(|side| !is_person(side));
    let stands_still = state.turn.saturating_sub(state.since) + 1 >= PATIENCE;
    if !stands_still && !is_shut(state, &rivals().collect::<Vec<_>>()) {
        return None;
    }
    let tiles = |side: Side| state.tiles.iter().filter(|tile| tile.side == Some(side)).count();
    let can_win = |side: &Side| state.people.len() > 1 || !is_person(side);
    let most = living.iter().copied().filter(can_win).rev().max_by_key(|&side| tiles(side))?;
    // Who holds the land the level asks for wins by that.
    let holds = |side: &Side| *side != most && state.streak[*side as usize] > 0;
    (!living.iter().any(holds)).then_some(most)
}

/// Whether no person can ever take a tile any more.
pub(crate) fn shut_in(state: &State) -> bool {
    !waits(state) && is_shut(state, &state.people)
}

/// Whether none of these sides can ever take a tile any more. One step is enough to look at: what stands in the way goes
/// only where something is taken.
fn is_shut(state: &State, sides: &[Side]) -> bool {
    let realms = realms(state);
    let is_open = |state: &State| {
        let mut all = state.clone();
        for &side in sides {
            all.learnt[side as usize] = learnable(state, side).to_vec();
        }
        realms.iter().filter(|realm| sides.contains(&realm.side)).any(|realm| opens(&all, realm))
    };
    // Mostly somebody can go on right now, and that is quick to see.
    !is_open(state) && !is_open(&lasting(state, &realms))
}

/// Whether the realm could take a tile beside it, with all the ore there is. Its side knows all it can learn.
fn opens(state: &State, realm: &Realm) -> bool {
    let Some(rank) = highest(state, realm) else { return false };
    beside(state, realm).into_iter().any(|at| needs(state, at, realm.side).is_some_and(|needs| needs <= rank))
}

/// The highest rank this realm has or could buy.
fn highest(state: &State, realm: &Realm) -> Option<Rank> {
    let has = |what, skill| state.allow.contains(&what) || learnable(state, realm.side).contains(&skill);
    let units = realm.tiles.iter().filter_map(|&at| state.tiles[at].unit).map(|unit| unit.rank);
    let mut rank = units.max().or(state.allow.contains(&Purchase::Unit).then_some(Rank::One))?;
    if rank == Rank::One && has(Purchase::Rank2, Skill::Rank2) {
        rank = Rank::Two;
    }
    if rank == Rank::Two && has(Purchase::Rank3, Skill::Rank3) {
        rank = Rank::Three;
    }
    Some(rank)
}

/// What is left once nobody does anything for long: no unit that goes dark, no light in a high tower that loses it
/// for a turn.
fn lasting(state: &State, realms: &[Realm]) -> State {
    let mut state = state.clone();
    overgrow(&mut state);
    for realm in realms {
        let Some(base) = realm.base else { continue };
        let mut goes_out = false;
        loop {
            let before = state.stores.get(&base).copied().unwrap_or_default();
            for _ in 0..ROUND {
                settle(&mut state, realm, base, &mut Vec::new());
                goes_out |= state.stores[&base].energy <= 0;
            }
            let store = state.stores[&base];
            if store.ore >= before.ore && store.energy >= before.energy {
                break;
            }
        }
        if goes_out {
            state.stores.entry(base).or_default().energy = 0;
        }
    }
    state
}

/// Spires on all land they can ever reach: R-FOR-03.
fn overgrow(state: &mut State) {
    let is_spires = |at: &TileId| state.tiles[*at].cover == Cover::Spires;
    let mut spires: Vec<TileId> = (0..state.tiles.len()).filter(is_spires).collect();
    while state.spires > 0
        && let Some(from) = spires.pop()
    {
        for &at in neighbours(state.n, from) {
            if feeds(state, at) {
                state.tiles[at].cover = Cover::Spires;
                spires.push(at);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Command, Event, apply};

    fn state(text: &str) -> State {
        text.parse().unwrap_or_else(|mistake| panic!("{mistake}"))
    }

    /// First steps, where nobody has more than rank 1. Every way to the other side has a unit on it.
    const FIRST: &str = "planet 2\nsides red blue\nallow unit\nspread 0\ngoal land 60 turns 1
        land 0 2-4 6 8-9 11-12 15-16 18-19 21
        red 0 3 6 9 12 15\nblue 2 4 19 21\nbase 0 2\nstore 0 9 9\nstore 2 9 9
        red rank1 3\nblue rank1 4";

    #[test]
    fn red_has_lost_with_more_tiles_too() {
        let red = state(&format!("{FIRST}\nred 8 11\nblue 16 18\nred rank1 8\nblue rank1 16 18"));
        assert_eq!(tie(&red), Some(Side::Blue));
        let equal = state(&format!("{FIRST}\nred 11\nblue 8 16 18\nred rank1 6\nblue rank1 8"));
        assert_eq!(tie(&equal), Some(Side::Blue));
        let holds = state(&format!("{equal}\nstreak 1 0 0 0"));
        assert_eq!(tie(&holds), None, "red wins by the land it holds");
    }

    #[test]
    fn of_several_people_the_one_with_the_most_tiles_wins() {
        let people = format!("{FIRST}\npeople red blue\nred 8 11\nblue 16 18\nred rank1 8");
        assert_eq!(tie(&state(&people)), None, "nobody guards 16");
        let first = state(&format!("{people}\nblue rank1 16 18"));
        assert_eq!(tie(&first), Some(Side::Red));
        assert_eq!(first.to_string().parse(), Ok(first.clone()));
        let mut other = first.clone();
        other.swap(Side::Red, Side::Blue);
        assert_eq!((tie(&other), &other.sides[..]), (Some(Side::Blue), &[Side::Blue, Side::Red][..]));
        other.swap(Side::Blue, Side::Red);
        assert_eq!(other, first);
    }

    #[test]
    fn the_match_ends_a_round_after_it_was_known() {
        let first = state(&format!("{FIRST}\nred 11\nblue 8 16 18\nred rank1 6\nblue rank1 8"));
        let end = |state: &State| apply(state, Command::End).unwrap().0;
        let half = end(&first);
        assert!(!half.shut, "the round is not complete");
        let known = end(&half);
        assert_eq!((known.shut, known.winner), (true, None));
        assert_eq!(known.to_string().parse(), Ok(known.clone()));
        let (over, events) = apply(&end(&known), Command::End).unwrap();
        assert_eq!((over.shut, over.winner), (true, Some(Side::Blue)));
        assert_eq!(events.last(), Some(&Event::Won { side: Side::Blue }));

        let opened = apply(&known, Command::Move { from: 6, to: 9 }).unwrap().0;
        let goes_on = end(&end(&opened));
        assert_eq!((goes_on.shut, goes_on.winner), (false, None), "6 is open to blue");
    }

    #[test]
    fn no_tie_while_a_tile_or_a_skill_is_left() {
        let free = format!("{FIRST}\nblue 8 16 18\nred rank1 6\nblue rank1 8");
        assert_eq!(tie(&state(&free)), None, "11 belongs to nobody");
        let shut = format!("{free}\nred 11");
        assert!(tie(&state(&shut)).is_some());
        for more in ["skills rank2", "skills blue rank2", "allow unit rank2", "goal ore 9", "winner red"] {
            assert_eq!(tie(&state(&format!("{shut}\n{more}"))), None, "{more}");
        }
        assert_eq!(tie(&state(&shut.replace("red rank1 6", ""))), None, "nobody stands on 6");
    }

    /// The heart: all land of blue is guarded by three high towers. Red has rank 2 on each tile beside it.
    const HEART: &str = "planet 4\nsides red blue\nallow unit\nspread 0\ngoal land 72 turns 3
        skills red rank2 panels drill\nskills blue rank2\nlearnt red rank2 panels
        land 1-2 4-5 7-10 12-13 15-17 20-22 24-26 29 32 35-36 39-40 42 45-46 55 58 60-61 65 68
        red 4 9 12-13 16-17 21 25-26 29 32 35-36 39-40 42 45-46 55 58 60-61 65 68
        blue 1-2 5 7-8 10 15 20 22 24\nbase 2 39\nhigh 1 7 22
        panels 4 9 12-13 16-17 21 25-26 29 32
        red rank2 4 9 12-13 16-17 21 25 29 35 45 58 60-61 65\nstore 39 5 5\nstore 2 5 3";

    #[test]
    fn high_towers_close_as_long_as_they_have_energy() {
        assert_eq!(tie(&state(&format!("{HEART}\npanels 5 8 10"))), Some(Side::Blue));
        let left = state(HEART);
        let after = |state: &State| {
            let realms = realms(state);
            let blue = realms.iter().find(|realm| realm.side == Side::Blue).unwrap();
            let mut next = state.clone();
            settle(&mut next, blue, 2, &mut Vec::new());
            next
        };
        assert_eq!([after(&left).stores[&2].energy, after(&after(&left)).stores[&2].energy], [1, 0]);
        assert_eq!(tie(&left), None, "no energy in two turns");
        let learns = format!("{HEART}\npanels 5 8 10\nskills blue rank2 rank3");
        assert_eq!(tie(&state(&learns)), None, "rank 3 is left to learn");
    }

    /// Blue has a unit on the way out of its fortress at each end.
    #[test]
    fn red_with_twenty_of_the_heart_has_lost() {
        let text = "red 9 12-13 16-17 21 25-26 29 32 35-36 39-40 42 45-46 55 65 68
            blue 1-2 4-5 7-8 10 15 20 22 24 58 60-61\nbase 2 39\nhigh 1 7 22
            panels 5 8-10 12-13 16-17 21 25-26 29 32
            red rank2 9 12-13 16-17 21 25 29 35 45 55 65\nblue rank2 58 61\nstore 39 5 5\nstore 2 5 3\nshut";
        let head = HEART.split("red 4").next().unwrap();
        let first = state(&format!("{head}{text}"));
        assert_eq!(first.tiles.iter().filter(|tile| tile.side == Some(Side::Red)).count(), 20);
        let end = |state: &State| apply(state, Command::End).unwrap().0;
        assert_eq!(end(&end(&first)).winner, Some(Side::Blue));
    }

    #[test]
    fn a_unit_that_goes_dark_does_not_stand_in_the_way() {
        let shut = format!("{FIRST}\nred 11\nblue 8 16 18\nred rank1 6\nblue rank1 8");
        let hungry = state(&format!("{shut}\ndrill 8 16 18-19 21\nblue rank1 18\nstore 2 9 9"));
        assert_eq!(tie(&hungry), None);
    }

    #[test]
    fn spires_take_the_energy_of_a_unit() {
        let shut = format!("{FIRST}\nred 11\nblue 8 16 18\nspires 21\nred rank1 6\nblue rank1 8")
            .replace("rank1", "rank2");
        assert_eq!(tie(&state(&shut)), Some(Side::Blue));
        assert_eq!(tie(&state(&format!("{shut}\nspread 10"))), None);
    }

    /// First steps with four free tiles behind blue, and red can take nothing.
    fn siege() -> State {
        state(
            &format!("{FIRST}\nred 11\nblue 8\nred rank1 6\nblue rank1 8")
                .replace("blue 2 4 19 21", "blue 2 4"),
        )
    }

    fn round(state: &State) -> State {
        let end = |state: &State| apply(state, Command::End).unwrap().0;
        end(&end(state))
    }

    #[test]
    fn ten_rounds_without_a_change_are_a_loss() {
        let mut first = siege();
        first.tiles[18].side = Some(Side::Blue);
        let known = (0..9).fold(first, |state, _| {
            assert!(!state.shut && state.winner.is_none(), "round {}", state.turn);
            round(&state)
        });
        assert_eq!((known.shut, known.winner), (true, None));
        assert_eq!(known.to_string().parse(), Ok(known.clone()));
        let over = round(&known);
        assert_eq!((over.shut, over.winner, over.turn), (true, Some(Side::Blue), 10));

        // A unit of blue steps back in the last round: that opens 8 for red.
        let half = apply(&known, Command::End).unwrap().0;
        let opened = apply(&half, Command::Move { from: 8, to: 18 }).unwrap().0;
        let goes_on = apply(&opened, Command::End).unwrap().0;
        assert_eq!((goes_on.shut, goes_on.winner, goes_on.since), (false, None, 10));
    }

    #[test]
    fn a_siege_with_a_tile_every_eighth_round_goes_on() {
        let mut state = siege();
        for at in [18, 19, 21, 16] {
            for _ in 0..7 {
                state = round(&state);
                assert_eq!((state.shut, state.winner), (false, None), "round {}", state.turn);
            }
            let half = apply(&state, Command::End).unwrap().0;
            let taken = apply(&half, Command::Beyond { base: 2, at }).unwrap().0;
            state = apply(&taken, Command::End).unwrap().0;
            assert_eq!(state.since, state.turn);
        }
        assert!(state.shut, "now nobody can take anything");
    }

    #[test]
    fn nobody_is_stuck_while_a_round_to_come_changes_the_planet() {
        let shut = format!("{FIRST}\nred 11\nblue 8 16 18\nred rank1 6\nblue rank1 8");
        for (more, sides) in
            [("", 1), ("when round 9", 1), ("when round 9 clear 8", 0), ("wave 9 blue rank1 8", 0)]
        {
            assert_eq!(tie(&state(&format!("{shut}\n{more}"))).iter().count(), sides, "{more}");
        }
        assert!(tie(&state(&format!("{shut}\nwhen round 9 clear 8\nhappened 0"))).is_some());
    }

    /// Four islands. Crossing leads from one to the other.
    #[test]
    fn of_several_rivals_the_one_with_the_most_tiles_wins() {
        let islands = "planet 3\nsides red yellow blue\nallow unit\nland 0-1 6-7 40-42
            red 0-1\nyellow 40-42\nblue 6-7\nbase 0 6 40\nstore 0 5 5\nstore 6 5 5\nstore 40 5 5";
        assert_eq!(tie(&state(islands)), Some(Side::Yellow));
        assert_eq!(tie(&state(&format!("{islands}\nskills red panels crossing"))), None);
    }
}
