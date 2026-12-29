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
    let text = "level 1 Held\nplanet 4\nland 1-2 5-7 9-23 51-52 55-63 65-66 68-70 148\nallow unit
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
    let level = Free { size: 4, rivals: 1, sharp: 3, planet: 1 }.level();
    let now = start(&level, 1);
    let mut before = now.clone();
    before.skills.retain(|&skill| skill < Skill::Tower);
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
