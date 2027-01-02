//! What a side can learn: R-SKL-01 to R-SKL-20.

use crate::act::{Event, Refusal, check_land};
use crate::state::{Cover, Purchase, STEPS, Side, State, Store, TileId, realm};

/// Ore for spires that are cleared: R-SKL-09.
pub const HARVEST: i32 = 2;
/// Ore for panels, a drill or a tower that is taken: R-SKL-18.
pub const SALVAGE: i32 = 2;
/// Energy for one ore: R-SKL-19.
pub const BARTER: i32 = 4;
/// What a new unit costs at most: R-SKL-20.
pub(crate) const CALLUP: i32 = 4;
/// Steps through own land for who has learnt the long walk: R-SKL-12.
const FAR: u32 = 6;
/// Energy for the first move a realm gives back in a turn, and how much dearer each next one is: R-SKL-08.
const AGAIN: i32 = 3;

/// In the order of the tree: `Skill::CHAINS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Skill {
    Rank2,
    Rank3,
    Panels,
    Crossing,
    Again,
    Drill,
    Harvest,
    Deep,
    Tower,
    High,
    Gate,
    Walk,
    Ram,
    Landing,
    Bright,
    Ember,
    Gardener,
    Salvage,
    Barter,
    Callup,
}

impl Skill {
    pub const ALL: [Skill; 20] = [
        Skill::Rank2,
        Skill::Rank3,
        Skill::Panels,
        Skill::Crossing,
        Skill::Again,
        Skill::Drill,
        Skill::Harvest,
        Skill::Deep,
        Skill::Tower,
        Skill::High,
        Skill::Gate,
        Skill::Walk,
        Skill::Ram,
        Skill::Landing,
        Skill::Bright,
        Skill::Ember,
        Skill::Gardener,
        Skill::Salvage,
        Skill::Barter,
        Skill::Callup,
    ];

    /// Those of the first galaxy, and all there are in free play and on the planet of a week.
    pub const FIRST: [Skill; 10] = [
        Skill::Rank2,
        Skill::Rank3,
        Skill::Panels,
        Skill::Crossing,
        Skill::Again,
        Skill::Drill,
        Skill::Harvest,
        Skill::Deep,
        Skill::Tower,
        Skill::High,
    ];

    /// Each is learnt from its first skill on.
    pub const CHAINS: [&[Skill]; 7] = [
        &[Skill::Rank2, Skill::Rank3],
        &[Skill::Panels, Skill::Crossing, Skill::Again],
        &[Skill::Drill, Skill::Harvest, Skill::Deep],
        &[Skill::Tower, Skill::High, Skill::Gate],
        &[Skill::Walk, Skill::Ram, Skill::Landing],
        &[Skill::Bright, Skill::Ember, Skill::Gardener],
        &[Skill::Salvage, Skill::Barter, Skill::Callup],
    ];

    /// Its chain in `CHAINS`, and its place there from 0.
    pub fn place(self) -> (usize, usize) {
        let places = Self::CHAINS.iter().enumerate();
        let mut found = places.filter_map(|(i, chain)| Some((i, chain.iter().position(|s| *s == self)?)));
        found.next().expect("every skill has a chain")
    }

    /// How dear it is, 1 to 3. Rank 3 is the second of its chain, but no cheaper than the third of another.
    fn tier(self) -> i32 {
        if self == Skill::Rank3 { 3 } else { self.place().1 as i32 + 1 }
    }

    /// The one before it in its chain.
    pub fn before(self) -> Option<Skill> {
        let (chain, place) = self.place();
        place.checked_sub(1).map(|before| Self::CHAINS[chain][before])
    }
}

/// What this side can learn in this level, in the order of the tree: R-SKL-01.
pub fn learnable(state: &State, side: Side) -> &[Skill] {
    state.own_skills[side as usize].as_ref().unwrap_or(&state.skills)
}

/// Ore for this skill, whichever realm of the side pays: R-SKL-04.
pub fn skill_price(state: &State, side: Side, skill: Skill) -> i32 {
    4 * skill.tier() + state.learnt[side as usize].len() as i32
}

pub(crate) fn knows(state: &State, side: Side, skill: Skill) -> bool {
    state.learnt[side as usize].contains(&skill)
}

/// How far a unit of this side walks through own land before its last step: R-UNIT-04, R-SKL-12.
pub fn steps(state: &State, side: Side) -> u32 {
    if knows(state, side, Skill::Walk) { FAR } else { STEPS }
}

/// Whether the side to move can use this skill.
fn taught(state: &State, skill: Skill) -> Result<(), Refusal> {
    match () {
        () if !learnable(state, state.side).contains(&skill) => Err(Refusal::NotAllowed),
        () if !knows(state, state.side, skill) => Err(Refusal::NotLearnt(skill)),
        () => Ok(()),
    }
}

/// Whether the side to move can buy this at all: R-SKL-02.
pub(crate) fn exists(state: &State, what: Purchase) -> Result<(), Refusal> {
    let skill = match what {
        Purchase::Unit => None,
        Purchase::Rank2 => Some(Skill::Rank2),
        Purchase::Rank3 => Some(Skill::Rank3),
        Purchase::Panels => Some(Skill::Panels),
        Purchase::Drill => Some(Skill::Drill),
        Purchase::Tower => Some(Skill::Tower),
        Purchase::High => Some(Skill::High),
    };
    match skill.filter(|skill| learnable(state, state.side).contains(skill)) {
        Some(skill) => taught(state, skill),
        None if state.allow.contains(&what) => Ok(()),
        None => Err(Refusal::NotAllowed),
    }
}

/// Every lesson the base on this tile can pay for.
pub(crate) fn lessons(state: &State, base: TileId) -> impl Iterator<Item = Skill> {
    learnable(state, state.side).iter().copied().filter(move |&skill| lesson(state, base, skill).is_ok())
}

/// Whether the side to move has a base on this tile.
fn seat(state: &State, base: TileId) -> Result<(), Refusal> {
    check_land(state, base)?;
    match state.tiles[base] {
        tile if tile.side != Some(state.side) => Err(Refusal::NotOwned),
        tile if tile.cover != Cover::Base => Err(Refusal::NoBase),
        _ => Ok(()),
    }
}

/// The price, if the side to move can learn this from its base on this tile: R-SKL-03.
fn lesson(state: &State, base: TileId, skill: Skill) -> Result<i32, Refusal> {
    seat(state, base)?;
    if !learnable(state, state.side).contains(&skill) {
        return Err(Refusal::NotAllowed);
    }
    let learnt = &state.learnt[state.side as usize];
    if learnt.contains(&skill) {
        return Err(Refusal::Learnt);
    }
    if let Some(before) = skill.before().filter(|before| !learnt.contains(before)) {
        return Err(Refusal::NotLearnt(before));
    }
    let price = skill_price(state, state.side, skill);
    let ore = state.stores.get(&base).map_or(0, |store| store.ore);
    if ore < price { Err(Refusal::CannotAfford { price, ore }) } else { Ok(price) }
}

/// Nothing on the planet changes, so there is no event.
pub(crate) fn learn(state: &State, base: TileId, skill: Skill) -> Result<(State, Vec<Event>), Refusal> {
    let price = lesson(state, base, skill)?;
    let mut state = state.clone();
    state.stores.entry(base).or_default().ore -= price;
    let learnt = &mut state.learnt[state.side as usize];
    learnt.push(skill);
    learnt.sort_unstable();
    Ok((state, Vec::new()))
}

/// The base that gives the unit on this tile its move back, and the energy it takes: R-SKL-08.
pub(crate) fn energy(state: &State, at: TileId) -> Result<(TileId, i32), Refusal> {
    check_land(state, at)?;
    let unit = state.tiles[at].unit.filter(|u| u.side == state.side).ok_or(Refusal::NoUnit)?;
    taught(state, Skill::Again)?;
    if !unit.acted {
        return Err(Refusal::NotActed);
    }
    let base = realm(state, at).and_then(|realm| realm.base).ok_or(Refusal::NoBase)?;
    let price = AGAIN * (1 + state.again.get(&base).map_or(0, |&given| given as i32));
    let energy = state.stores.get(&base).map_or(0, |store| store.energy);
    if energy < price { Err(Refusal::LacksEnergy { price, energy }) } else { Ok((base, price)) }
}

/// Nothing on the planet changes but the unit's move, so there is no event.
pub(crate) fn again(state: &State, at: TileId) -> Result<(State, Vec<Event>), Refusal> {
    let (base, price) = energy(state, at)?;
    let mut state = state.clone();
    state.stores.entry(base).or_default().energy -= price;
    *state.again.entry(base).or_default() += 1;
    state.tiles[at].unit.iter_mut().for_each(|unit| unit.acted = false);
    Ok((state, Vec::new()))
}

/// Whether the base on this tile has the energy for an ore: R-SKL-19.
pub(crate) fn barters(state: &State, base: TileId) -> Result<(), Refusal> {
    seat(state, base)?;
    taught(state, Skill::Barter)?;
    let energy = state.stores.get(&base).map_or(0, |store| store.energy);
    if energy < BARTER { Err(Refusal::LacksEnergy { price: BARTER, energy }) } else { Ok(()) }
}

/// Nothing on the planet changes, so there is no event.
pub(crate) fn barter(state: &State, base: TileId) -> Result<(State, Vec<Event>), Refusal> {
    barters(state, base)?;
    let mut state = state.clone();
    *state.stores.entry(base).or_default() += Store { ore: 1, energy: -BARTER };
    state.earned[state.side as usize] += 1;
    Ok((state, Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::steps as far;
    use crate::{Command, State, apply, campaign, forecast, legal, neighbours, price, reach, read_levels};

    const LEVEL: &str = "level 1
        planet 2
        allow unit panels
        skills rank2 rank3 drill
        stock red 30 9
        land 0-9
        red 0-3
        base 2
        red rank1 1";

    fn first(lines: &str) -> State {
        read_levels(&format!("{LEVEL}\n{lines}")).unwrap().remove(0).first
    }

    fn after(state: &State, commands: &[Command]) -> State {
        commands.iter().fold(state.clone(), |state, &command| apply(&state, command).unwrap().0)
    }

    #[test]
    fn each_skill_makes_the_next_one_dearer() {
        let state = first("");
        let learn = |skill| Command::Learn(2, skill);
        for (before, price) in
            [(vec![], 4), (vec![learn(Skill::Rank2)], 5), (vec![learn(Skill::Rank2), learn(Skill::Rank3)], 6)]
        {
            let state = after(&state, &before);
            let next = after(&state, &[learn(Skill::Drill)]);
            assert_eq!(state.stores[&2].ore - next.stores[&2].ore, price);
        }
        let poor = State { stores: [(2, Store { ore: 3, energy: 9 })].into(), ..state };
        assert_eq!(apply(&poor, learn(Skill::Drill)), Err(Refusal::CannotAfford { price: 4, ore: 3 }));
    }

    #[test]
    fn a_chain_is_learnt_in_order() {
        let state = first("");
        let refused = |state: &State, at, skill| apply(state, Command::Learn(at, skill)).unwrap_err();
        assert_eq!(refused(&state, 2, Skill::Rank3), Refusal::NotLearnt(Skill::Rank2));
        assert_eq!(refused(&state, 2, Skill::Panels), Refusal::NotAllowed);
        assert_eq!(refused(&state, 1, Skill::Rank2), Refusal::NoBase);
        assert_eq!(refused(&state, 5, Skill::Rank2), Refusal::NotOwned);
        let state = after(&state, &[Command::Learn(2, Skill::Rank2)]);
        assert_eq!(refused(&state, 2, Skill::Rank2), Refusal::Learnt);
        let lessons = legal(&state).into_iter().filter(|command| matches!(command, Command::Learn(..)));
        assert_eq!(
            lessons.collect::<Vec<_>>(),
            [Command::Learn(2, Skill::Rank3), Command::Learn(2, Skill::Drill)]
        );
    }

    #[test]
    fn the_first_ten_are_whole_without_the_others() {
        assert_eq!(Skill::CHAINS.concat(), Skill::ALL);
        assert_eq!(Skill::ALL[..10], Skill::FIRST);
        for skill in Skill::ALL {
            assert_eq!(skill.to_string().parse(), Ok(skill));
        }
    }

    #[test]
    fn a_listed_thing_exists_once_learnt() {
        let state = first("rival blue still hostility 0\nblue 4-5\nbase 5\nlearnt blue rank2 drill");
        assert_eq!(apply(&state, Command::Rank(1)), Err(Refusal::NotLearnt(Skill::Rank2)));
        assert_eq!(apply(&state, Command::Drill(0)), Err(Refusal::NotLearnt(Skill::Drill)));
        assert!(apply(&state, Command::Panels(0)).is_ok(), "not listed, but allowed");
        after(&state, &[Command::Learn(2, Skill::Rank2), Command::Rank(1)]);
        after(&state, &[Command::End, Command::Drill(4)]);
    }

    #[test]
    fn a_state_keeps_its_skills_as_text() {
        let state = first("learnt red drill rank2");
        assert_eq!(state.learnt[0], [Skill::Rank2, Skill::Drill]);
        assert_eq!(state.to_string().parse(), Ok(state));
    }

    #[test]
    fn a_state_keeps_its_towers_as_text() {
        let state = first("allow unit tower high\nskills tower high\nlearnt red tower\ntower 0\nhigh 3");
        assert_eq!((state.tiles[0].cover, state.tiles[3].cover), (Cover::Tower, Cover::High));
        assert_eq!(state.allow, [Purchase::Unit, Purchase::Tower, Purchase::High]);
        assert_eq!(Skill::High.before(), Some(Skill::Tower));
        assert_eq!(state.to_string().parse(), Ok(state));
    }

    #[test]
    fn r_skl_01_a_side_may_have_a_list_of_its_own() {
        let both = "rival blue still hostility 0\nblue 4-5\nbase 5\nstock blue 30 9\nskills blue tower high";
        let state = first(both);
        assert_eq!(learnable(&state, Side::Red), [Skill::Rank2, Skill::Rank3, Skill::Drill]);
        assert_eq!(learnable(&state, Side::Blue), [Skill::Tower, Skill::High]);
        assert_eq!(apply(&state, Command::Learn(2, Skill::Tower)), Err(Refusal::NotAllowed));
        let blue = after(&state, &[Command::End]);
        assert_eq!(apply(&blue, Command::Learn(5, Skill::Rank2)), Err(Refusal::NotAllowed));
        after(&blue, &[Command::Learn(5, Skill::Tower), Command::Tower(4)]);

        for (lines, written) in [
            ("skills blue tower high", "skills rank2 rank3 drill\nskills blue tower high\n"),
            ("skills red", "skills rank2 rank3 drill\nskills red\n"),
            ("", "allow unit panels\nskills rank2 rank3 drill\nspread"),
        ] {
            let state = first(lines);
            assert!(state.to_string().contains(written), "{state}");
            assert_eq!(state.to_string().parse(), Ok(state));
        }
        let wrong = read_levels(&format!("{LEVEL}\nskills blue tower\nlearnt blue tower high")).unwrap_err();
        assert_eq!(wrong.what, "no line `skills` before this one lists `high`");
    }

    #[test]
    fn r_skl_02_towers_are_learnt_or_allowed() {
        let state = first("skills tower high");
        assert_eq!(apply(&state, Command::Tower(0)), Err(Refusal::NotLearnt(Skill::Tower)));
        let state = after(&state, &[Command::Learn(2, Skill::Tower), Command::Tower(0)]);
        assert_eq!(apply(&state, Command::High(0)), Err(Refusal::NotLearnt(Skill::High)));
        after(&state, &[Command::Learn(2, Skill::High), Command::High(0)]);

        let state = first("allow tower high\nskills");
        after(&state, &[Command::Tower(0), Command::High(0)]);
        assert_eq!(apply(&first(""), Command::Tower(0)), Err(Refusal::NotAllowed));
    }

    #[test]
    fn the_reader_refuses_a_skill_without_the_one_before() {
        let mistake = |line: &str| read_levels(&format!("{LEVEL}\n{line}")).unwrap_err().what;
        assert_eq!(mistake("skills panels again"), "`again` comes only with `crossing`");
        assert_eq!(mistake("learnt red rank3"), "`rank3` comes only with `rank2`");
        assert_eq!(mistake("learnt red panels"), "no line `skills` before this one lists `panels`");
    }

    #[test]
    fn no_skills_without_the_line() {
        for level in campaign().into_iter().take(17) {
            let mut state = level.first;
            state.stores.values_mut().for_each(|store| store.ore = 100);
            let base = *state.stores.keys().find(|&&at| state.tiles[at].side == Some(Side::Red)).unwrap();
            for skill in Skill::ALL {
                assert_eq!(apply(&state, Command::Learn(base, skill)), Err(Refusal::NotAllowed));
            }
            assert!(!legal(&state).iter().any(|command| matches!(command, Command::Learn(..))));
            let text = state.to_string();
            assert!(!text.contains("skills") && !text.contains("learnt"));
        }
    }

    /// A level that lists the first eight. Tiles 0, 1 4, 2 5 7 and 3 6 8 9 are the rows of a triangle.
    fn tree(lines: &str) -> State {
        let text = format!(
            "level 1
            planet 3
            skills rank2 rank3 panels crossing again drill harvest deep
            {lines}"
        );
        read_levels(&text).unwrap().remove(0).first
    }

    const CROSSING: &str = "learnt red panels crossing";
    const AGAIN: &str = "learnt red panels crossing again";

    #[test]
    fn the_last_step_goes_over_one_tile_of_water() {
        let map = "rival blue still hostility 0\nland 0-1 6-7 9 40\nred 0-1 6\nblue 7\nbase 0
            stock blue 0 0\ndrill 7";
        // Blue needs a base, far from all this.
        let map = format!("{map}\nland 60\nblue 60\nbase 60");
        let state = tree(&format!("{map}\nred rank1 1\n{CROSSING}"));
        // Over 5 to 6. Not on from there to 40, not over 5 and 8 to 9, and no drill for rank 1.
        assert_eq!(reach(&state, 1), [6]);
        after(&state, &[Command::Move { from: 1, to: 6 }]);
        assert_eq!(reach(&tree(&format!("{map}\nred rank2 1\n{CROSSING}")), 1), [6, 7]);
        assert_eq!(reach(&tree(&format!("{map}\nred rank2 1\nlearnt blue panels crossing")), 1), []);
    }

    #[test]
    fn a_move_given_back_costs_more_each_time() {
        let map = "land 0-9\nred 0-2\nbase 0\nstock red 5 20\nred rank1 1";
        let mut state = tree(&format!("{map}\n{AGAIN}"));
        assert_eq!(apply(&state, Command::Again(1)), Err(Refusal::NotActed));
        let mut at = 1;
        for (to, energy) in [(2, 17), (1, 11), (2, 2)] {
            state = after(&state, &[Command::Move { from: at, to }, Command::Again(to)]);
            assert_eq!(state.stores[&0].energy, energy);
            assert_eq!(state.to_string().parse(), Ok(state.clone()));
            at = to;
        }
        state = after(&state, &[Command::Move { from: 2, to: 1 }]);
        assert_eq!(apply(&state, Command::Again(1)), Err(Refusal::LacksEnergy { price: 12, energy: 2 }));
        assert!(!legal(&state).contains(&Command::Again(1)));

        // The next turn: 2, and what three tiles give and one unit eats.
        state = after(&state, &[Command::End, Command::Move { from: 1, to: 2 }]);
        assert!(legal(&state).contains(&Command::Again(2)));
        assert_eq!(after(&state, &[Command::Again(2)]).stores[&0].energy, 1);

        let acted = |lines| tree(&format!("land 0-9\nred 0-1 6\nbase 0\nred rank1 1! 6!\n{lines}"));
        assert_eq!(apply(&acted(AGAIN), Command::Again(6)), Err(Refusal::NoBase));
        let without = apply(&acted(CROSSING), Command::Again(1));
        assert_eq!(without, Err(Refusal::NotLearnt(Skill::Again)));
    }

    #[test]
    fn realms_that_join_add_up_what_they_gave_back() {
        let state =
            tree(&format!("land 0-9\nred 0-1 6 8\nbase 0 8\nstock red 5 9\nred rank1 1! 6!\n{AGAIN}"));
        let state = after(&state, &[Command::Again(1), Command::Again(6)]);
        let state = after(&state, &[Command::Move { from: 1, to: 5 }]);
        let [store] = state.stores.values().collect::<Vec<_>>()[..] else { panic!("one realm") };
        assert_eq!(store.energy, 12);
        assert_eq!(after(&state, &[Command::Again(5)]).stores.values().next().unwrap().energy, 3);
    }

    #[test]
    fn cleared_spires_bring_ore() {
        let map = "land 0-9\nred 0-1 4\nbase 0\nred rank1 1\nspires 2 4";
        let (with, without) =
            (tree(&format!("{map}\nlearnt red drill harvest")), tree(&format!("{map}\nlearnt red drill")));
        for (to, ore) in [(2, 7), (4, 7), (7, 5)] {
            let go = [Command::Move { from: 1, to }];
            assert_eq!(after(&with, &go).stores[&0].ore, ore, "to {to}");
            assert_eq!(after(&without, &go).stores[&0].ore, 5, "to {to}, without");
            assert_eq!(after(&with, &go).random, after(&without, &go).random);
        }

        // Over water the tile belongs to a realm that has no base yet, so nobody gets it.
        let island = "land 0-1 6\nred 0-1\nbase 0\nred rank1 1\nspires 6";
        let state = tree(&format!("{island}\nlearnt red panels crossing drill harvest"));
        let state = after(&state, &[Command::Move { from: 1, to: 6 }]);
        assert_eq!((state.stores[&0].ore, state.stores.len()), (5, 1));
    }

    #[test]
    fn a_deep_drill_gives_three() {
        let map = "land 0-9\nred 0-2 4\nbase 0\nstock red 0 6\ndrill 1-2 4";
        for (learnt, ore) in [("drill harvest deep", 6), ("drill harvest", 4)] {
            let state = tree(&format!("{map}\nlearnt red {learnt}"));
            // The base gives 1 ore, and 1 energy more: 7 for the drills.
            let next = forecast(&state).state;
            assert_eq!(next.stores[&0], Store { ore: 1 + ore, energy: 1 });
            assert_eq!(next.earned[0], 1 + ore);
        }
    }

    /// A level of size 3 that lists all skills. Red has learnt the one before this one in its chain, and this one where
    /// `has` says so.
    fn with(skill: Skill, has: bool, lines: &str) -> State {
        let all = Skill::ALL.map(|skill| skill.to_string()).join(" ");
        let chain = Skill::CHAINS[skill.place().0].iter().take(skill.place().1 + usize::from(has));
        let learnt: String = chain.map(|skill| format!(" {skill}")).collect();
        let text = format!("level 1\nplanet 3\nskills {all}\nlearnt red{learnt}\n{lines}");
        read_levels(&text).unwrap().remove(0).first
    }

    #[test]
    fn r_skl_11_a_gate_leads_to_all_towers_of_the_realm() {
        let map = |red: &str| format!("land 0-91\nred {red}\nbase 50\ntower 0 91\nred rank1 1 40");
        let near = |at: TileId| neighbours(3, at).iter().copied();
        let own = map("0-91");
        let (state, without) = (with(Skill::Gate, true, &own), with(Skill::Gate, false, &own));
        assert!(near(91).all(|to| reach(&state, 1).contains(&to) && !reach(&without, 1).contains(&to)));
        assert_eq!(reach(&state, 1).len(), reach(&without, 1).len() + 5);
        assert_eq!(reach(&state, 40), reach(&without, 40), "no tower stands beside it");
        let to = near(91).next().unwrap();
        assert_eq!(after(&state, &[Command::Move { from: 1, to }]).tiles[to].unit.unwrap().side, Side::Red);
        // Land that is not joined is another realm.
        let cut = with(Skill::Gate, true, &map(&format!("0-60 91 {to}")));
        assert!(!reach(&cut, 1).contains(&to));
    }

    #[test]
    fn r_skl_12_the_long_walk_is_six_steps() {
        for (has, most) in [(true, 6), (false, 4)] {
            let state = with(Skill::Walk, has, "land 0-91\nred 0-91\nbase 50\nred rank1 0");
            let far = far(3, 0, |_| true);
            let walked = reach(&state, 0).into_iter().map(|to| far[to].unwrap()).max();
            assert_eq!(walked, Some(most));
        }
    }

    #[test]
    fn r_skl_13_rank_2_walks_past_a_tower_and_into_it() {
        let state = |has, tower: &str, energy: u32| {
            let map = format!("land 0-9\nred 0-1 4\nblue 2 5 7-8\nbase 0 8\nstock blue 0 {energy}");
            with(Skill::Ram, has, &format!("rival blue still hostility 0\n{map}\n{tower} 2\nred rank2 1"))
        };
        assert_eq!(reach(&state(true, "tower", 9), 1), [2, 4, 5, 7]);
        assert_eq!(reach(&state(false, "tower", 9), 1), [4]);
        assert_eq!(reach(&state(true, "high", 9), 1), [4], "a high tower lets nobody in");
        assert_eq!(reach(&state(false, "high", 0), 1), [2, 4, 5, 7], "but for one without energy");
    }

    #[test]
    fn r_skl_14_a_unit_that_lands_can_still_move() {
        for has in [true, false] {
            let state = with(Skill::Landing, has, "land 0-9\nred 0-1 4\nbase 0");
            let state = after(&state, &[Command::Beyond { base: 0, at: 2 }]);
            assert_eq!(apply(&state, Command::Move { from: 2, to: 3 }).is_ok(), has);
        }
    }

    #[test]
    fn r_skl_15_bright_panels_give_three() {
        for (has, energy) in [(true, 7), (false, 5)] {
            let state = with(Skill::Bright, has, "land 0-9\nred 0-2\nbase 0\nstock red 0 0\npanels 1-2");
            assert_eq!(forecast(&state).state.stores[&0], Store { ore: 1, energy });
        }
    }

    #[test]
    fn r_skl_16_a_unit_without_energy_glows_for_one_turn() {
        let map = "land 0-9\nred 0-2\nbase 0\nstock red 0 0\ndrill 2\nred rank2 1 2";
        let end = |state: &State| forecast(state).state;
        let units = |state: &State| [1, 2].map(|at| state.tiles[at].unit.map(|unit| unit.ember));
        let first = end(&with(Skill::Ember, true, map));
        assert_eq!(units(&first), [Some(true), Some(false)], "two energy feed one of them");
        assert_eq!(first.to_string().parse(), Ok(first.clone()));
        assert_eq!(units(&end(&first)), [None, Some(false)]);
        // Panels in between, and it is fed again.
        let fed = State { stores: [(0, Store { ore: 0, energy: 2 })].into(), ..first };
        assert_eq!(units(&end(&fed)), [Some(false); 2]);
        assert_eq!(units(&end(&with(Skill::Ember, false, map))), [None, Some(false)]);
    }

    #[test]
    fn r_skl_17_no_spires_grow_on_land_that_is_tended() {
        for has in [true, false] {
            let state = with(Skill::Gardener, has, "spread 100\nland 0-9\nred 0-1 4\nbase 0\nspires 2 5");
            let grown = (0..8).fold(state, |state, _| forecast(&state).state);
            let on = |at: TileId| grown.tiles[at].cover == Cover::Spires;
            assert!([3, 6, 7, 8, 9].into_iter().all(on), "wild land");
            assert_eq!([1, 4].map(on), [!has; 2], "own land");
        }
    }

    #[test]
    fn r_skl_18_what_is_taken_brings_ore() {
        let map = "rival blue still hostility 0\nland 0-9\nred 0-1\nblue 2 4-5 7-9\nbase 0 9\nred rank3 1";
        for (cover, gains) in [("panels 4", 2), ("drill 4", 2), ("tower 4", 2), ("spires 4", 0)] {
            for has in [true, false] {
                let state = with(Skill::Salvage, has, &format!("{map}\n{cover}"));
                let next = after(&state, &[Command::Move { from: 1, to: 4 }]);
                let gains = if has { gains } else { 0 };
                assert_eq!((next.stores[&0].ore, next.earned[0]), (5 + gains, gains), "{cover}");
            }
        }
    }

    #[test]
    fn r_skl_19_four_energy_become_one_ore() {
        let map = "land 0-9\nred 0-2\nbase 0\nstock red 1 9";
        let mut state = with(Skill::Barter, true, map);
        for store in [Store { ore: 2, energy: 5 }, Store { ore: 3, energy: 1 }] {
            assert!(legal(&state).contains(&Command::Barter(0)));
            state = after(&state, &[Command::Barter(0)]);
            assert_eq!(state.stores[&0], store);
        }
        assert_eq!(state.earned[0], 2);
        let refused = |state: &State, at| apply(state, Command::Barter(at)).unwrap_err();
        assert_eq!(refused(&state, 0), Refusal::LacksEnergy { price: 4, energy: 1 });
        assert_eq!(refused(&state, 1), Refusal::NoBase);
        assert_eq!(refused(&with(Skill::Barter, false, map), 0), Refusal::NotLearnt(Skill::Barter));
    }

    #[test]
    fn r_skl_20_a_new_unit_costs_four_at_most() {
        let units = |last: u32| format!("land 0-9\nred 0-9\nbase 0\nred rank1 1-{last}");
        for (has, last, costs) in [(true, 2, 3), (true, 3, 4), (true, 7, 4), (false, 7, 8)] {
            let state = with(Skill::Callup, has, &units(last));
            assert_eq!(price(&state, Purchase::Unit, 0), Some(costs), "{last} units");
        }
    }
}
