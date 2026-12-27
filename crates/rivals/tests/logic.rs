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
