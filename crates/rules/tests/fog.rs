//! What a side sees and knows: R-FOG-01 to R-FOG-07.

use rules::*;

/// Red has its base here, on the other side of the planet.
fn red() -> TileId {
    let far = steps(&[0]);
    (0..162).max_by_key(|at| far[*at]).unwrap()
}

/// A planet of size 4, all land, in fog. Red has its base and the tiles around it, blue the same on 0.
fn level(lines: &str) -> State {
    let list = |tiles: Vec<TileId>| tiles.iter().map(|at| format!(" {at}")).collect::<String>();
    let home = |base| list(neighbours(4, base).iter().copied().chain([base]).collect());
    let text = format!(
        "level 1\nplanet 4\nfog\nland 0-161\nspread 0\nrival blue still hostility 0\nskills panels crossing tower high
        red{}\nblue{}\nbase 0 {}\n{lines}",
        home(red()),
        home(0),
        red(),
    );
    read_levels(&text).unwrap().remove(0).first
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
        let (next, _) = apply(&state, command).unwrap_or_else(|why| panic!("{command:?}: {why:?}"));
        assert_eq!(next.to_string().parse().as_ref(), Ok(&next));
        next
    })
}

#[test]
fn land_and_towers_see_two_tiles() {
    let far = steps(&[red()]);
    for what in ["", "tower", "high"] {
        let more =
            if what.is_empty() { String::new() } else { format!("{what} {}", neighbours(4, red())[0]) };
        let sees = seen(&level(&more), Side::Red);
        for at in 0..162 {
            let now = if far[at] <= 3 { Seen::Now } else { Seen::Never };
            assert_eq!(sees[at], now, "{what}: {at}, {} steps away", far[at]);
        }
    }
}

#[test]
fn nobody_sees_farther_or_steps_into_the_fog_before_the_turn_ends() {
    let far = steps(&[red()]);
    let out = |from: TileId| {
        let near = neighbours(4, from).iter().copied();
        near.filter(|&at| far[at] == far[from] + 1).min().unwrap()
    };
    let unit = neighbours(4, red())[0];
    let [two, three] = [out(unit), out(out(unit))];
    let state = level(&format!("red rank1 {unit}\nstock red 90 90"));
    let before = seen(&state, Side::Red);
    let buy = |at| Command::Beyond { base: red(), at };
    let state = send(&state, &[Command::Move { from: unit, to: two }, buy(three)]);
    assert_eq!(seen(&state, Side::Red), before);
    assert_eq!(apply(&state, buy(out(three))), Err(Refusal::Unseen));
    assert!(!legal(&known(&state, Side::Red)).contains(&buy(out(three))));
    let after = seen(&send(&state, &[Command::End]), Side::Red);
    let now = steps(&[three]);
    assert!(
        (0..162)
            .all(|at| (after[at] == Seen::Now) == (far[at] <= 3 || now[at] <= 2 || steps(&[two])[at] <= 2))
    );
}

#[test]
fn seen_before_keeps_what_was_built_and_no_unit() {
    // Red stands on a lone tile beside blue, and blue takes it.
    let far = steps(&[0]);
    let out = (0..162).find(|&at| far[at] == 2).unwrap();
    let door = neighbours(4, out).iter().copied().find(|&at| far[at] == 1).unwrap();
    let drill = neighbours(4, 0).iter().copied().find(|&at| at != door && steps(&[out])[at] <= 2).unwrap();
    let state = level(&format!("drill {drill}\nred {out}\nred rank1 {out}\nblue rank2 {door}"));
    let sees = |state: &State, at| seen(state, Side::Red)[at];
    let taken = send(&state, &[Command::End, Command::Move { from: door, to: out }, Command::End]);
    assert_eq!([0, drill, out].map(|at| sees(&taken, at)), [Seen::Now; 3], "red sees it happen");
    let state = send(&taken, &[Command::End]);
    assert_eq!([0, drill, out].map(|at| sees(&state, at)), [Seen::Before; 3]);
    assert_eq!(sees(&state, red()), Seen::Now);
    let knows = known(&state, Side::Red);
    assert_eq!((knows.tiles[out].side, knows.tiles[out].unit), (Some(Side::Blue), None));
    assert_eq!((knows.tiles[drill].cover, knows.tiles[0].cover), (Cover::Drill, Cover::Base));

    // Where several people play, each one's fog goes with the side.
    let mut other = state.clone();
    other.swap(Side::Red, Side::Blue);
    assert_eq!(seen(&other, Side::Blue), seen(&state, Side::Red));
    assert_eq!(known(&other, Side::Blue).tiles[out].side, Some(Side::Red));

    // What comes later stays hidden.
    let mut later = state.clone();
    later.tiles[drill].cover = Cover::Empty;
    later.stores.get_mut(&0).unwrap().ore = 99;
    assert_eq!(*known(&later, Side::Red), *knows);
    assert_eq!(known(&state, Side::Blue).tiles[drill], state.tiles[drill]);
}

/// A tile of blue is in sight, the tower behind it is not.
#[test]
fn a_side_knows_why_it_cannot_enter() {
    let far = steps(&[red()]);
    let (shut, tower) = (1..162)
        .flat_map(|at| neighbours(4, at).iter().map(move |&near| (at, near)))
        .find(|&(at, near)| far[at] == 3 && far[near] == 4)
        .unwrap();
    let state = level(&format!("blue {shut} {tower}\ntower {tower}"));
    assert_eq!([shut, tower].map(|at| seen(&state, Side::Red)[at]), [Seen::Now, Seen::Before]);
    assert_eq!(needs(&known(&state, Side::Red), shut, Side::Red), Some(Rank::Three));
    // It falls out of sight, and that is known too.
    let mut state = state;
    state.tiles[tower].cover = Cover::Empty;
    let state = send(&state, &[Command::End]);
    assert_eq!(needs(&known(&state, Side::Red), shut, Side::Red), Some(Rank::One));
}

#[test]
fn the_bar_shows_what_is_known_and_the_win_the_truth() {
    let mut state = level("goal land 60 turns 1");
    let far = steps(&[red()]);
    let open = far.iter().filter(|steps| **steps > 3).count();
    // Red stands on a corner of the planet, which has five tiles around it.
    let known = Share { land: 162, sides: [6, 0, 0, 0], open };
    assert_eq!(share(&state, Side::Red), known);
    // Blue takes nearly all of it, out of sight.
    (0..162).filter(|at| far[*at] > 3).for_each(|at| state.tiles[at].side = Some(Side::Blue));
    assert_eq!(share(&state, Side::Red), known);
    assert_eq!(share(&state, Side::Blue).sides[0], 0);
    let over = send(&state, &[Command::End, Command::End]);
    assert_eq!((over.winner, &over.fog), (Some(Side::Blue), &None));
    assert_eq!(seen(&over, Side::Red), [Seen::Now; 162]);
}

#[test]
fn a_level_gives_land_in_the_fog_and_takes_the_fog_away() {
    let far = steps(&[red(), 0]);
    let given = (0..162).max_by_key(|at| far[*at]).unwrap();
    let state = level(&format!("when round 2 give red {given}\nwhen round 3 fog off"));
    let round = [Command::End, Command::End];
    let state = send(&state, &round);
    assert_eq!(seen(&state, Side::Red)[given], Seen::Now);
    assert_eq!(known(&state, Side::Red).tiles[given], state.tiles[given]);
    assert_eq!(send(&state, &round).fog, None);
}

#[test]
fn what_a_side_has_learnt_is_known_once_it_was_met() {
    let far = steps(&[red()]);
    let edge = (0..162).find(|at| far[*at] == 3).unwrap();
    for (met, learnt) in [(String::new(), vec![]), (format!("blue {edge}"), vec![Skill::Panels])] {
        let state = level(&format!("learnt blue panels\n{met}"));
        assert_eq!(known(&state, Side::Red).learnt[Side::Blue as usize], learnt, "{met}");
    }
}

#[test]
fn without_fog_all_is_known() {
    let state = Free { size: 4, rivals: 1, sharp: 1, planet: 1 }.level().first;
    assert!(matches!(known(&state, Side::Red), std::borrow::Cow::Borrowed(_)));
    assert!(!state.to_string().contains("fog"));
    let text = |line: &str| read_levels(&format!("level 1\nplanet 2\nland 0-9\nred 0-3\nbase 0\n{line}"));
    assert_eq!(text("fog pink").unwrap_err().what, "`fog` stands alone");
    assert!(text("fog").unwrap()[0].first.fog.is_some() && text("").unwrap()[0].first.fog.is_none());
}
