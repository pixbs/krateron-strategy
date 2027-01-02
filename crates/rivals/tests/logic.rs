use rivals::Mind;
use rules::*;

/// The commands of one turn of a rich yellow in the first match, without `End`.
fn turn(logic: Logic, hostility: u32, seed: u32) -> Vec<Command> {
    let mut state = start(&campaign()[11], 1);
    state.stores.values_mut().for_each(|store| store.ore = 30);
    let mut state = apply(&state, Command::End).unwrap().0;
    let mut mind = Mind::new(&state, Rival { side: Side::Yellow, hostility, logic }, seed);
    let mut commands = Vec::new();
    loop {
        let command = mind.choose(&state);
        if command == Command::End {
            return commands;
        }
        state = apply(&state, command).unwrap().0;
        commands.push(command);
    }
}

#[test]
fn each_logic_plays_its_part() {
    assert_eq!(turn(Logic::Still, 50, 1), []);
    let greedy = turn(Logic::Greedy, 50, 1);
    assert!(greedy.len() > 3);
    assert_eq!(turn(Logic::Short, 50, 1), greedy[..3]);
    assert!((0..20).any(|seed| turn(Logic::Random, 50, seed) != turn(Logic::Random, 50, 0)));
    assert_eq!(turn(Logic::Random, 50, 7), turn(Logic::Random, 50, 7));
}

/// Red stands behind towers and does nothing. Only tile 11 is open to rank 1: far from the unit on 55, and in reach
/// of the red one on 10.
#[test]
fn a_unit_goes_around_towers() {
    let text = "level 1\nplanet 4\nland 1-2 5-7 9-23 51-52 55-63 65-66 68-70 148\nallow unit
        rival blue greedy hostility 40\nred 10 12-13 23 58 60-62 65-66 68 70 148
        blue 1-2 5-7 9 15-22 51-52 55-57 59\nbase 12 17\ntower 13 60 68 148\nhigh 2 19
        red rank1 23 62\nred rank2 10\nblue rank1 55\nstock blue 0 20";
    let level = read_levels(text).unwrap().remove(0);
    let mut state = level.first.clone();
    while state.turn < 2 {
        state = apply(&state, Command::End).unwrap().0;
        let mut mind = Mind::new(&state, level.rivals[0], 1);
        while state.side == Side::Blue {
            state = apply(&state, mind.choose(&state)).unwrap().0;
        }
    }
    assert_eq!(state.tiles[11].side, Some(Side::Blue));
}

#[test]
fn a_match_from_before_the_towers_plays_the_same() {
    plays_the_same(Skill::Tower);
}

#[test]
fn a_match_from_before_the_new_ten_plays_the_same() {
    plays_the_same(Skill::Gate);
}

/// A match with the skills before this one, kept as commands, is the same where there are more.
fn plays_the_same(first: Skill) {
    let level = Free { size: 4, rivals: 1, sharp: 3, planet: 1 }.level();
    let now = start(&level, 1);
    let mut before = now.clone();
    before.skills.retain(|&skill| skill < first);
    let mut again = now.clone();
    while before.turn < 12 && before.winner.is_none() {
        let mut mind = Mind::new(&before, Rival { side: before.side, ..level.rivals[0] }, 1);
        let side = before.side;
        while before.side == side && before.winner.is_none() {
            let command = mind.choose(&before);
            before = apply(&before, command).unwrap().0;
            again = apply(&again, command).unwrap().0;
        }
    }
    assert!(before.learnt.iter().any(|learnt| !learnt.is_empty()));
    before.skills = now.skills;
    assert!(before == again);
}

/// Every logic plays all sides of a free planet with all skills, so that towers are built too.
#[test]
fn no_rival_stands_on_its_own_base_or_tower() {
    for logic in [Logic::Random, Logic::Short, Logic::Greedy] {
        let level = Free { size: 4, rivals: 2, sharp: 3, planet: 3 }.level();
        let mut state = start(&level, 1);
        state.learnt = std::array::from_fn(|_| Skill::ALL.to_vec());
        while state.turn < 30 && state.winner.is_none() {
            let side = state.side;
            let mut mind = Mind::new(&state, Rival { side, hostility: 60, logic }, 7);
            while state.side == side && state.winner.is_none() {
                state = apply(&state, mind.choose(&state)).unwrap().0;
                for tile in state.tiles.iter().filter(|tile| tile.unit.is_some()) {
                    assert!(!matches!(tile.cover, Cover::Base | Cover::Tower | Cover::High), "{logic:?}");
                }
            }
        }
    }
}

/// The heart: blue has a strip outside, red has rank 2 on each tile beside him but 29. Red can take nothing, and blue does
/// not want 29.
#[test]
fn a_match_that_stands_still_ends() {
    let mut state: State =
        "planet 4\nsides red blue\nallow unit\nspread 0\ngoal land 72 turns 3\nturn 20 red\nsince 20
        skills red rank2 panels drill\nskills blue rank2\nlearnt red rank2 panels drill
        land 1-2 4-5 7-10 12-13 15-17 20-22 24-26 29 32 35-36 39-40 42 45-46 55 58 60-61 65 68
        red 9 12-13 16-17 21 25-26 29 32 35-36 39-40 42 45-46 55
        blue 1-2 4-5 7-8 10 15 20 22 24 58 60-61 65 68\nbase 2 39\nhigh 1 7 22
        panels 9 12-13 16-17 21 25-26 32 36 40
        red rank2 9 12-13 16-17 21 25 35 45 55\nblue rank2 58 68\nstore 39 6 12\nstore 2 3 5"
            .parse()
            .unwrap();
    while state.winner.is_none() && state.turn < 40 {
        assert_eq!(state.shut, state.turn == 29);
        state = apply(&state, Command::End).unwrap().0;
        let mut mind = Mind::new(&state, Rival { side: Side::Blue, hostility: 40, logic: Logic::Greedy }, 7);
        while state.side == Side::Blue && state.winner.is_none() {
            state = apply(&state, mind.choose(&state)).unwrap().0;
        }
    }
    assert_eq!((state.winner, state.turn), (Some(Side::Blue), 30));
}

/// A match in fog, and at each turn the same with other land, units and ore wherever the side to move does not look now.
#[test]
fn a_rival_in_fog_does_the_same_whatever_it_cannot_see() {
    let mut level = Free { size: 5, rivals: 2, sharp: 3, planet: 3 }.level();
    Fog::lay(&mut level.first);
    let mut state = start(&level, 1);
    let mut compared = 0;
    while state.turn < 14 && state.winner.is_none() {
        let side = state.side;
        let sees = seen(&state, side);
        // Its light shows from outside, and comes from a store that may lie in the fog.
        let high = |at: usize| sees[at] == Seen::Now && state.tiles[at].cover == Cover::High;
        let compares = !(0..sees.len()).any(high);
        for logic in [Logic::Random, Logic::Short, Logic::Greedy].into_iter().filter(|_| compares) {
            let foe = if side == Side::Red { Side::Green } else { Side::Red };
            let mut other = state.clone();
            other.random = Random(99);
            for (at, tile) in other.tiles.iter_mut().enumerate().filter(|(at, _)| sees[*at] != Seen::Now) {
                let unit = Unit { side: foe, rank: Rank::Three, born: 0, acted: false, ember: false };
                let (land, unit) = (at % 3 > 0, (at % 7 == 1).then_some(unit));
                *tile = Tile { land, side: unit.map(|_| foe), cover: Cover::Empty, base_born: None, unit };
            }
            other.stores.retain(|at, _| other.tiles[*at].cover == Cover::Base);
            let knows = known(&state, side);
            if knows.tiles.iter().all(|tile| tile.side != Some(foe)) {
                other.learnt[foe as usize] = Skill::ALL.to_vec();
            }
            let think = |state: &State| {
                let mut mind = Mind::new(state, Rival { side, hostility: 50, logic }, 7);
                std::iter::repeat_with(|| mind.choose(state)).take(4).collect::<Vec<_>>()
            };
            assert_eq!(think(&state), think(&other), "{side:?} in turn {}, {logic:?}", state.turn);
            compared += usize::from(sees.contains(&Seen::Before));
        }
        let mut mind = Mind::new(&state, Rival { side, hostility: 50, logic: Logic::Greedy }, 7);
        while state.side == side && state.winner.is_none() {
            state = apply(&state, mind.choose(&state)).expect("a rival gives legal commands").0;
        }
    }
    assert!(compared > 10, "little was seen before");
}

/// With all skills, so that towers, water and long ways are in it. Whatever a side can do by what it knows, it can do.
#[test]
fn matches_in_fog_come_to_an_end_and_nobody_is_refused() {
    let mut over = 0;
    for planet in 0..4 {
        let mut level = Free { size: 4, rivals: 1, sharp: 3, planet }.level();
        level.first.skills = Skill::ALL.to_vec();
        level.first.learnt = std::array::from_fn(|_| Skill::ALL.to_vec());
        Fog::lay(&mut level.first);
        let mut state = start(&level, 1);
        while state.turn < 60 && state.winner.is_none() {
            let side = state.side;
            let mut mind = Mind::new(&state, Rival { side, ..level.rivals[0] }, planet);
            while state.side == side && state.winner.is_none() {
                let truth = legal(&state);
                let missing =
                    legal(&known(&state, side)).into_iter().find(|command| !truth.contains(command));
                assert_eq!(missing, None, "{side:?} in turn {}", state.turn);
                state = apply(&state, mind.choose(&state)).expect("a rival gives legal commands").0;
            }
        }
        over += u32::from(state.winner.is_some());
    }
    assert!(over >= 3, "{over} of 4 are over after 60 turns");
}
