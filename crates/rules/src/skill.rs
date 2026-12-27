//! What a side can learn: R-SKL-01 to R-SKL-05.

use crate::act::{Event, Refusal, check_land};
use crate::state::{Cover, Purchase, Side, State, TileId};

/// In the order of the tree: three chains of three.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Skill {
    Rank2,
    Guard,
    Rank3,
    Panels,
    Crossing,
    Again,
    Drill,
    Harvest,
    Deep,
}

impl Skill {
    pub const ALL: [Skill; 9] = [
        Skill::Rank2,
        Skill::Guard,
        Skill::Rank3,
        Skill::Panels,
        Skill::Crossing,
        Skill::Again,
        Skill::Drill,
        Skill::Harvest,
        Skill::Deep,
    ];

    /// Its place in its chain, 1 to 3.
    pub fn tier(self) -> i32 {
        self as i32 % 3 + 1
    }

    /// The one before it in its chain.
    pub fn before(self) -> Option<Skill> {
        (self.tier() > 1).then(|| Skill::ALL[self as usize - 1])
    }
}

/// Ore for this skill, whichever realm of the side pays: R-SKL-04.
pub fn skill_price(state: &State, side: Side, skill: Skill) -> i32 {
    4 * skill.tier() + state.learnt[side as usize].len() as i32
}

/// Whether the side to move can buy this at all: R-SKL-02.
pub(crate) fn exists(state: &State, what: Purchase) -> Result<(), Refusal> {
    let skill = match what {
        Purchase::Unit => None,
        Purchase::Rank2 => Some(Skill::Rank2),
        Purchase::Rank3 => Some(Skill::Rank3),
        Purchase::Panels => Some(Skill::Panels),
        Purchase::Drill => Some(Skill::Drill),
    };
    match skill.filter(|skill| state.skills.contains(skill)) {
        Some(skill) if state.learnt[state.side as usize].contains(&skill) => Ok(()),
        Some(skill) => Err(Refusal::NotLearnt(skill)),
        None if state.allow.contains(&what) => Ok(()),
        None => Err(Refusal::NotAllowed),
    }
}

/// Every lesson the base on this tile can pay for.
pub(crate) fn lessons(state: &State, base: TileId) -> impl Iterator<Item = Skill> {
    state.skills.iter().copied().filter(move |&skill| lesson(state, base, skill).is_ok())
}

/// The price, if the side to move can learn this from its base on this tile: R-SKL-03.
fn lesson(state: &State, base: TileId, skill: Skill) -> Result<i32, Refusal> {
    check_land(state, base)?;
    if state.tiles[base].side != Some(state.side) {
        return Err(Refusal::NotOwned);
    }
    if state.tiles[base].cover != Cover::Base {
        return Err(Refusal::NoBase);
    }
    if !state.skills.contains(&skill) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Command, State, Store, apply, campaign, legal, read_levels};

    const LEVEL: &str = "level 1 Tree
        planet 2
        allow unit panels
        skills rank2 guard rank3 drill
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
            [(vec![], 4), (vec![learn(Skill::Rank2)], 5), (vec![learn(Skill::Rank2), learn(Skill::Guard)], 6)]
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
        assert_eq!(refused(&state, 2, Skill::Guard), Refusal::NotLearnt(Skill::Rank2));
        assert_eq!(refused(&state, 2, Skill::Panels), Refusal::NotAllowed);
        assert_eq!(refused(&state, 1, Skill::Rank2), Refusal::NoBase);
        assert_eq!(refused(&state, 5, Skill::Rank2), Refusal::NotOwned);
        let state = after(&state, &[Command::Learn(2, Skill::Rank2)]);
        assert_eq!(refused(&state, 2, Skill::Rank2), Refusal::Learnt);
        let lessons = legal(&state).into_iter().filter(|command| matches!(command, Command::Learn(..)));
        assert_eq!(
            lessons.collect::<Vec<_>>(),
            [Command::Learn(2, Skill::Guard), Command::Learn(2, Skill::Drill)]
        );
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
    fn the_reader_refuses_a_skill_without_the_one_before() {
        let mistake = |line: &str| read_levels(&format!("{LEVEL}\n{line}")).unwrap_err().what;
        assert_eq!(mistake("skills rank2 rank3"), "`rank3` comes only with `guard`");
        assert_eq!(mistake("learnt red guard"), "`guard` comes only with `rank2`");
        assert_eq!(mistake("learnt red panels"), "no line `skills` before this one lists `panels`");
    }

    #[test]
    fn no_skills_without_the_line() {
        for level in campaign() {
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
}
