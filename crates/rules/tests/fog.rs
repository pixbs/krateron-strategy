//! What a side sees and knows: R-FOG-01 to R-FOG-07.

use rules::*;

/// Red has its base here, on the other side of the planet.
fn red() -> TileId {
    let far = steps(&[0]);
    (0..162).max_by_key(|at| far[*at]).unwrap()
}

/// A planet of size 4, all land but these tiles, in fog. Red has its base and the tiles around it, blue the same on 0.
fn level(water: &[TileId], lines: &str) -> State {
    let list = |tiles: Vec<TileId>| tiles.iter().map(|at| format!(" {at}")).collect::<String>();
    let home = |base| list(neighbours(4, base).iter().copied().chain([base]).collect());
    let text = format!(
        "level 1\nplanet 4\nfog dust\nland{}\nspread 0\nrival blue still hostility 0\nskills panels crossing tower high
        red{}\nblue{}\nbase 0 {}\n{lines}",
        list((0..162).filter(|at| !water.contains(at)).collect()),
        home(red()),
        home(0),
        red(),
    );
    let level = read_levels(&text).unwrap().remove(0);
    assert_eq!(level.fog.as_deref(), Some("dust"));
    level.first
}

/// The steps from each tile to the nearest of these.
fn steps(from: &[TileId]) -> Vec<usize> {
    let mut steps = vec![usize::MAX; 162];
    let mut met = from.to_vec();
    from.iter().for_each(|&at| steps[at] = 0);
    let mut next = 0;
    while let Some(&at) = met.get(next) {
        next += 1;
        for &near in neighbours(4, at) {
            if steps[near] == usize::MAX {
                steps[near] = steps[at] + 1;
                met.push(near);
            }
        }
    }
    steps
}

fn send(state: &State, commands: &[Command]) -> State {
    commands.iter().fold(state.clone(), |state, &command| {
        let (next, events) = apply(&state, command).unwrap_or_else(|why| panic!("{command:?}: {why:?}"));
        assert!(!events.iter().any(|event| matches!(event, Event::Stopped { .. })), "{command:?}");
        assert_eq!(next.to_string().parse().as_ref(), Ok(&next));
        next
    })
}

#[test]
fn land_sees_two_tiles_and_a_tower_three() {
    let state = level(&[], "");
    let far = steps(&[red()]);
    let sees = seen(&state, Side::Red);
    for at in 0..162 {
        let now = if far[at] <= 3 { Seen::Now } else { Seen::Never };
        assert_eq!(sees[at], now, "{at}, {} steps away", far[at]);
    }
    let edge = neighbours(4, red())[0];
    let (far, tower) = (steps(&[red()]), steps(&[edge]));
    for what in ["tower", "high"] {
        let sees = seen(&level(&[], &format!("{what} {edge}")), Side::Red);
        let now = |at: TileId| far[at] <= 3 || tower[at] <= 3;
        assert!((0..162).all(|at| (sees[at] == Seen::Now) == now(at)), "{what}");
    }
}

#[test]
fn seen_before_keeps_what_was_built_and_no_unit() {
    // Red stands on a lone tile beside blue, and blue takes it back.
    let far = steps(&[0]);
    let out = (0..162).find(|&at| far[at] == 2).unwrap();
    let drill = neighbours(4, 0)[0];
    let mut state = level(&[], &format!("drill {drill}\nred {out}\nred rank1 {out}"));
    let sees = |state: &State, at| seen(state, Side::Red)[at];
    assert_eq!((sees(&state, 0), sees(&state, drill)), (Seen::Now, Seen::Now));
    assert!(known(&state, Side::Red).tiles[0].cover == Cover::Base);

    let door = neighbours(4, out).iter().copied().find(|&at| far[at] == 1).unwrap();
    let blue = Unit { side: Side::Blue, rank: Rank::Two, born: 0, acted: false, ember: false };
    state.tiles[door].unit = Some(blue);
    let state = send(&state, &[Command::End, Command::Move { from: door, to: out }]);
    assert_eq!((sees(&state, 0), sees(&state, out)), (Seen::Before, Seen::Before));
    assert_eq!(sees(&state, red()), Seen::Now);
    let knows = known(&state, Side::Red);
    assert_eq!(
        (knows.tiles[out].side, knows.tiles[out].unit),
        (Some(Side::Blue), None),
        "who loses it knows"
    );
    assert_eq!(knows.tiles[drill].cover, Cover::Drill);

    // What comes later stays hidden.
    let mut later = state.clone();
    later.tiles[drill].cover = Cover::Empty;
    later.stores.get_mut(&0).unwrap().ore = 99;
    assert_eq!(*known(&later, Side::Red), *knows);
    assert_eq!(known(&state, Side::Blue).tiles[drill], state.tiles[drill]);
}

/// Red has Crossing and a unit at the water. Over it, 2 tiles away, a tile of blue is in sight, the tower behind it is not.
#[test]
fn a_unit_stops_before_what_nobody_saw() {
    let far = steps(&[red()]);
    let water: Vec<TileId> = (0..162).filter(|&at| far[at] == 2).collect();
    let (shore, tower) = (1..162)
        .flat_map(|at| neighbours(4, at).iter().map(move |&near| (at, near)))
        .find(|&(at, near)| far[at] == 3 && far[near] == 4)
        .unwrap();
    let unit = neighbours(4, red()).iter().copied().find(|&at| steps(&[at])[shore] == 2).unwrap();
    let blue =
        format!("blue {shore} {tower}\nbase {tower}\nlearnt red panels crossing tower\nstock red 20 20");
    let open = level(&water, &format!("{blue}\nred rank2 {unit}"));
    let mut shut = open.clone();
    shut.tiles[tower] = Tile { cover: Cover::Tower, base_born: None, ..shut.tiles[tower] };
    shut.stores.remove(&tower);

    let go = Command::Move { from: unit, to: shore };
    assert_eq!(seen(&shut, Side::Red)[shore], Seen::Now);
    assert_eq!(seen(&shut, Side::Red)[tower], Seen::Never);
    assert_eq!(known(&open, Side::Red), known(&shut, Side::Red));
    send(&open, &[go]);
    let (next, events) = apply(&shut, go).unwrap();
    assert_eq!(events, [Event::Stopped { at: shore }]);
    assert!(next.tiles[unit].unit.unwrap().acted);
    assert_eq!(next.tiles[shore], shut.tiles[shore]);
    assert_eq!(known(&next, Side::Red).tiles[tower].cover, Cover::Tower);
    let again = |state: &State| legal(&known(state, Side::Red)).contains(&go);
    let rested = |mut state: State| {
        state.tiles[unit].unit.as_mut().unwrap().acted = false;
        state
    };
    assert!(again(&shut) && !again(&rested(next.clone())));
    assert_eq!(apply(&rested(next), go).unwrap_err(), Refusal::Forbidden);

    // A new unit is not paid for.
    let buy = Command::Beyond { base: red(), at: shore };
    let (next, events) = apply(&shut, buy).unwrap();
    assert_eq!((events, &next.stores), (vec![Event::Stopped { at: shore }], &shut.stores));
    assert_eq!(apply(&next, buy).unwrap_err(), Refusal::Forbidden);
}

#[test]
fn the_bar_shows_what_is_known_and_the_win_the_truth() {
    let mut state = level(&[], "goal land 60 turns 1");
    let all = Share { land: 162, sides: [7, 0, 0, 0], open: 162 - 1 - 5 - 10 - 15 };
    let far = steps(&[red()]);
    let open = far.iter().filter(|steps| **steps > 3).count();
    assert_eq!(share(&state, Side::Red), Share { open, ..all });
    // Blue takes nearly all of it, out of sight.
    (0..162).filter(|at| far[*at] > 3).for_each(|at| state.tiles[at].side = Some(Side::Blue));
    assert_eq!(share(&state, Side::Red), Share { open, ..all });
    assert_eq!(share(&state, Side::Blue).sides[0], 0);
    let over = send(&state, &[Command::End, Command::End]);
    assert_eq!((over.winner, &over.fog), (Some(Side::Blue), &None));
    assert_eq!(seen(&over, Side::Red), [Seen::Now; 162]);
}

#[test]
fn without_fog_all_is_known() {
    let state = Free { size: 4, rivals: 1, sharp: 1, planet: 1 }.level().first;
    assert!(matches!(known(&state, Side::Red), std::borrow::Cow::Borrowed(_)));
    assert!(!state.to_string().contains("fog"));
    let text = |line: &str| read_levels(&format!("level 1\nplanet 2\nland 0-9\nred 0-3\nbase 0\n{line}"));
    assert_eq!(text("fog pink").unwrap_err().what, "fog looks like one of: dark, dust, mist, cloud");
    assert!(text("fog").unwrap()[0].fog.is_none() && text("fog").unwrap()[0].first.fog.is_some());
}
