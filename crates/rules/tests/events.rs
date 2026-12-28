//! What the golden logs do not hold: the order of events, and what is new since them.

use rules::*;

fn state(text: &str) -> State {
    text.parse().unwrap_or_else(|mistake| panic!("{mistake}"))
}

fn unit(side: Side, rank: Rank, born: u32, acted: bool) -> Unit {
    Unit { side, rank, born, acted }
}

/// Red walks from 1 onto the yellow base on 4. That cuts yellow in two and joins two red realms.
#[test]
fn one_move_takes_cuts_and_joins() {
    let state = state(
        "planet 2
        sides red yellow
        turn 5 red
        land 0-5 8 15 19-20
        red 0-1 19-20
        yellow 2-5 8 15
        base 0@3 4@2 20@1
        spires 5 8 15
        red rank3 1@4
        yellow rank2 4@2
        store 0 1 1
        store 4 9 10
        store 20 5 5",
    );
    let (red, yellow) = (Side::Red, Side::Yellow);
    let (next, events) = apply(&state, Command::Move { from: 1, to: 4 }).unwrap();
    assert_eq!(
        events,
        [
            Event::Taken { at: 4, unit: unit(yellow, Rank::Two, 2, false), by: red },
            Event::Moved { from: 1, to: 4, unit: unit(red, Rank::Three, 4, true) },
            Event::Claimed { at: 4, side: red, before: Some(yellow) },
            Event::BaseTaken { at: 4, side: yellow, by: red, ore: 2 },
            Event::BaseMoved { from: 4, to: 3, side: yellow },
            Event::BaseFounded { at: 2, side: yellow },
            Event::Joined { at: 20, gone: 0, side: red },
        ]
    );
    let stores: Vec<_> = next.stores.iter().map(|(at, s)| (*at, s.ore, s.energy)).collect();
    assert_eq!(stores, [(2, 2, 4), (3, 5, 6), (20, 8, 6)]);
}

#[test]
fn end_of_turn() {
    let state = state(
        "planet 2
        spread 100
        land 0-3 39-40
        red 0-3
        base 0
        drill 1
        spires 40
        red rank1 2@1 3@0
        red rank3 0@2
        store 0 0 0",
    );
    let (_, events) = apply(&state, Command::End).unwrap();
    let side = Side::Red;
    assert_eq!(
        events,
        [
            Event::Dark { at: 0, unit: unit(side, Rank::Three, 2, false) },
            Event::Idle { at: 1, side },
            Event::Income { at: 0, side, change: Store { ore: 1, energy: 1 } },
            Event::Spread { from: 40, to: 39 },
            Event::Turn { side, turn: 1 },
        ]
    );
}

#[test]
fn spires_alone_hold_no_base() {
    let state = state(
        "planet 2
        sides red yellow
        land 1-5
        red 1
        yellow 2-5
        base 1 4
        spires 2-3 5
        red rank2 1
        store 1 5 5
        store 4 5 5",
    );
    let (next, events) = apply(&state, Command::Move { from: 1, to: 4 }).unwrap();
    assert!(events.contains(&Event::Fell { tiles: vec![3, 5], side: Side::Yellow }));
    assert!(events.contains(&Event::Fell { tiles: vec![2], side: Side::Yellow }));
    assert!(forecast(&next).wins, "R-VIC-01");
}

#[test]
fn goal_of_energy() {
    let mut state = start(&campaign()[4], 1);
    let [neck, left, right, far] =
        [(19, 4), (20, 3), (21, 1), (1, 0)].map(|(from, to)| Command::Move { from, to });
    for command in [neck, left, right, Command::Panels(4), Command::End, far] {
        assert!(!forecast(&state).wins, "too early: {command:?}");
        state = apply(&state, command).unwrap().0;
    }
    assert!(forecast(&state).wins);

    // Losing a unit lifts the income, and does not count.
    let mut poor = start(&campaign()[4], 1);
    poor.goal = Goal::Energy(1);
    poor.stores.values_mut().for_each(|store| store.energy = 0);
    let forecast = forecast(&poor);
    let gains = |e: &Event| matches!(e, Event::Income { change, .. } if change.energy == 1);
    assert!(forecast.events.iter().any(gains) && !forecast.wins);
}

/// Four units eat all there is, and all land is red.
#[test]
fn useful_is_stricter_than_legal() {
    let full = "planet 2
        land 1-4
        red 1-4
        base 2
        red rank1 1-2
        red rank2 3
        store 2 5 0";
    let hungry = state(&format!("allow unit\n{full}"));
    assert!(legal(&hungry).contains(&Command::Unit(4)));
    assert_eq!(useful(&hungry), Useful::default());
    assert_eq!(apply(&hungry, Command::Panels(4)), Err(Refusal::NotAllowed));

    let ranks = state(&format!("allow panels rank2\n{full}"));
    assert_eq!(useful(&ranks), Useful { units: vec![1, 2], land: vec![1], ..Useful::default() });
    assert_eq!(price(&ranks, Purchase::Rank2, 1), Some(2));
    assert_eq!(needs(&ranks, 3, Side::Yellow), Some(Rank::Three));
    assert_eq!(needs(&ranks, 4, Side::Yellow), Some(Rank::One));
}

/// Tiles 0, 1 4, 2 5 7 and 3 6 8 9 are the rows of a triangle.
fn towers(lines: &str) -> State {
    state(&format!("planet 3\nsides red yellow\nallow tower high\nland 0-9\n{lines}"))
}

fn after(state: &State, command: Command) -> State {
    apply(state, command).unwrap_or_else(|refusal| panic!("{command:?}: {refusal:?}")).0
}

#[test]
fn r_bld_04_05_the_first_tower_is_free_each_makes_the_next_one_dearer() {
    let mut state = towers("red 0-8\nyellow 9\nbase 0\nred rank1 1\nstore 0 12 0");
    let side = Side::Red;
    for (command, what, price) in [
        (Command::Tower(1), Purchase::Tower, 0),
        (Command::High(1), Purchase::High, 3),
        (Command::Tower(2), Purchase::Tower, 3),
        (Command::High(2), Purchase::High, 4),
    ] {
        assert!(legal(&state).contains(&command));
        let (next, events) = apply(&state, command).unwrap();
        let (Command::Tower(at) | Command::High(at)) = command else { unreachable!() };
        assert_eq!(events, [Event::Made { at, what, side }]);
        assert_eq!(state.stores[&0].ore - next.stores[&0].ore, price, "{command:?}");
        state = next;
    }
    assert_eq!((state.tiles[1].cover, state.tiles[1].unit.is_some()), (Cover::High, true));
    let refused = |command| apply(&state, command).unwrap_err();
    assert_eq!(refused(Command::Tower(3)), Refusal::CannotAfford { price: 4, ore: 2 });
    assert_eq!(refused(Command::Tower(1)), Refusal::NotEmpty);
    assert_eq!(refused(Command::High(1)), Refusal::NoTower);
    assert_eq!(refused(Command::High(3)), Refusal::NoTower);
    assert_eq!(refused(Command::Tower(9)), Refusal::NotOwned);
}

#[test]
fn r_bld_06_r_eco_06_a_high_tower_eats_and_never_goes_dark() {
    // The base gives 1, the high towers take 6, the tower gives nothing.
    let state = towers("sides red\nred 0-2 4\nbase 0\nhigh 1-2\ntower 4\nred rank1 0\nstore 0 0 6");
    let forecast = forecast(&state);
    assert_eq!(forecast.state.stores[&0], Store { ore: 1, energy: 0 });
    assert!(forecast.state.tiles[0].unit.is_some());

    let next = after(&after(&state, Command::End), Command::End);
    assert_eq!(next.stores[&0], Store { ore: 2, energy: 0 });
    assert!(next.tiles[0].unit.is_none(), "units pay first");
    assert_eq!((next.tiles[1].cover, next.tiles[2].cover), (Cover::High, Cover::High));
}

#[test]
fn r_bld_03_r_unit_06_07_a_tower_that_is_entered_is_gone() {
    let entered = |rank: &str, whose: &str, cover: &str, energy: u32| {
        let store = format!("store 9 5 {energy}");
        let state = towers(&format!("red 0\nyellow 9 {whose}\nbase 0 9\n{store}\n{cover} 1\nred {rank} 0"));
        apply(&state, Command::Move { from: 0, to: 1 }).map(|(next, events)| {
            assert_eq!(next.tiles[1].cover, Cover::Empty);
            events.into_iter().find(|e| matches!(e, Event::Cleared { .. })).unwrap()
        })
    };
    let (tower, high) =
        (Event::Cleared { at: 1, cover: Cover::Tower }, Event::Cleared { at: 1, cover: Cover::High });
    let shut = Err(Refusal::Forbidden);
    // 1 lies in a realm with the base on 9: together they are one.
    assert_eq!(entered("rank2", "1-8", "tower", 5), shut);
    assert_eq!(entered("rank3", "1-8", "tower", 5), Ok(tower.clone()));
    assert_eq!(entered("rank3", "1-8", "high", 1), shut);
    assert_eq!(entered("rank2", "1-8", "high", 0), Ok(high.clone()));
    assert_eq!(entered("rank1", "1-8", "high", 0), shut);
    // Nobody's.
    assert_eq!(entered("rank1", "", "tower", 5), shut);
    assert_eq!(entered("rank2", "", "tower", 5), Ok(tower));
    assert_eq!(entered("rank2", "", "high", 5), Ok(high));
    let own = towers("red 0-1\nbase 0\ntower 1\nred rank1 0");
    assert_eq!(after(&own, Command::Move { from: 0, to: 1 }).tiles[1].cover, Cover::Tower);
}

#[test]
fn r_grd_01_02_03_a_tower_guards_its_tile_and_those_beside_it() {
    let map = "red 0\nyellow 1-2 4-5 7\nbase 0 2\nred rank1 0";
    let asks = |state: &State, tiles: [TileId; 5]| tiles.map(|at| needs(state, at, Side::Red));
    let (all, two, three, nobody) = (Some(Rank::One), Some(Rank::Two), Some(Rank::Three), None);

    let tower = towers(&format!("{map}\ntower 4"));
    // 3 lies beside no tower, 2 is a base.
    assert_eq!(asks(&tower, [4, 1, 5, 7, 3]), [three, three, three, three, all]);
    assert_eq!(needs(&tower, 1, Side::Yellow), all, "own land");
    let step = Command::Move { from: 0, to: 1 };
    assert_eq!(apply(&tower, step), Err(Refusal::Forbidden));
    assert_eq!(reach(&tower, 0), []);
    let ranked = |rank: &str| towers(&format!("{}\ntower 4", map.replace("rank1", rank)));
    assert_eq!(apply(&ranked("rank2"), step), Err(Refusal::Forbidden));
    after(&ranked("rank3"), step);

    let high = |energy| towers(&format!("{map}\nstore 2 5 {energy}\nhigh 4\ntower 7"));
    // 7 has a tower of its own.
    assert_eq!(
        asks(&high(1), [4, 1, 5, 7, 2]),
        [nobody, nobody, nobody, nobody, two],
        "the strongest counts"
    );
    assert_eq!(asks(&high(0), [4, 1, 5, 7, 2]), [three, all, three, three, two], "R-GRD-06");
}

#[test]
fn r_grd_05_a_tower_of_nobody_guards_nothing() {
    let state = towers("red 0\nyellow 1-2 5\nbase 0 2\nhigh 4");
    assert_eq!([1, 5].map(|at| needs(&state, at, Side::Red)), [Some(Rank::One); 2]);
    assert_eq!(needs(&state, 4, Side::Red), Some(Rank::Two));
}

#[test]
fn r_for_03_spires_do_not_seed_a_tower() {
    for (cover, spreads) in [("", true), ("tower 39", false), ("high 39", false)] {
        let state = state(&format!("planet 2\nspread 100\nland 0 39-40\nred 0\nbase 0\nspires 40\n{cover}"));
        let events = apply(&state, Command::End).unwrap().1;
        assert_eq!(events.contains(&Event::Spread { from: 40, to: 39 }), spreads, "{cover}");
    }
}

#[test]
fn r_cap_02_a_new_base_takes_a_tower_last() {
    let taken = |covers: &str| {
        let state = towers(&format!("red 0\nyellow 1 2 5\nbase 0 1\nred rank3 0\n{covers}"));
        let events = apply(&state, Command::Move { from: 0, to: 1 }).unwrap().1;
        let moved = |e: &Event| if let Event::BaseMoved { to, .. } = e { Some(*to) } else { None };
        events.iter().find_map(moved).unwrap()
    };
    assert_eq!(taken("tower 2\npanels 5"), 5);
    assert_eq!(taken("high 5\nspires 2"), 5);
}

#[test]
fn r_vic_03_a_rival_wins_by_land_where_the_goal_is_ore() {
    let map = "goal ore 99\nspread 0\nred 0\nyellow 1-6\nbase 0 1\nstore 0 0 9\nstore 1 0 9";
    let mut state = towers(map);
    for turn in 0..3 {
        assert_eq!((state.winner, state.streak), (None, [0, turn, 0, 0]));
        state = after(&after(&state, Command::End), Command::End);
    }
    assert_eq!(state.winner, Some(Side::Yellow));

    let mut state = towers(&map.replace("yellow 1-6", "yellow 1").replace("red 0", "red 0 2-9"));
    for _ in 0..8 {
        state = after(&state, Command::End);
    }
    assert_eq!(state.winner, None, "red has its own goal");
}

#[test]
fn a_tower_alone_makes_no_base_call() {
    let state = towers("red 0-9\nbase 0\nstore 0 9 9");
    assert!(legal(&state).contains(&Command::Tower(1)));
    assert_eq!(useful(&state), Useful::default());
}

#[test]
fn a_tower_is_useful_where_it_shuts_a_rival_out() {
    let ready = |lines: &str| useful(&towers(&format!("red 0-1\nyellow 2-9\nbase 0\nstore 0 9 9\n{lines}")));
    let near = (2..10).find(|at| neighbours(3, 1).contains(at)).unwrap();
    assert_eq!(ready(&format!("yellow rank1 {near}")), Useful { land: vec![1], ..Useful::default() });
    assert_eq!(ready(&format!("yellow rank2 {near}")).land, [1]);
    assert_eq!(ready(&format!("yellow rank3 {near}")), Useful::default());
    assert_eq!(ready(&format!("yellow rank1 {near}\nstore 0 0 9")).land, [1], "the first is free");
}

#[test]
fn a_base_calls_only_for_a_unit_that_starves_nobody() {
    let ready = |energy: u32| {
        useful(&state(&format!(
            "planet 2\nallow unit panels\nland 1-4\nred 1-4\nbase 2\nred rank2 1 3\nstore 2 9 {energy}"
        )))
    };
    assert_eq!(ready(9).bases, [2]);
    assert_eq!((ready(0).bases, ready(0).land), (vec![], vec![1]));
}

/// The triangle of `towers`, with yellow far away.
fn frontier(lines: &str) -> State {
    state(&format!("planet 3\nsides red yellow\nallow unit\nland 0-9 40\nyellow 40\nbase 40\n{lines}"))
}

#[test]
fn r_unit_01_a_new_unit_on_own_land_can_move_and_clears_spires() {
    let state = frontier("red 0-2\nbase 0\nspires 2\nstore 0 9 0");
    let side = Side::Red;
    let made = |at| Event::Made { at, what: Purchase::Unit, side };
    let (next, events) = apply(&state, Command::Unit(1)).unwrap();
    assert_eq!(events, [made(1)]);
    assert_eq!(next.tiles[1].unit, Some(unit(side, Rank::One, 0, false)));
    let (next, events) = apply(&state, Command::Unit(2)).unwrap();
    assert_eq!(events, [Event::Cleared { at: 2, cover: Cover::Spires }, made(2)]);
    assert_eq!(next.tiles[2].unit, Some(unit(side, Rank::One, 0, false)));
    assert_eq!((next.tiles[2].cover, next.stores[&0].ore), (Cover::Empty, 8));
}

#[test]
fn r_unit_01_a_new_unit_on_new_land_has_moved_but_not_where_spires_stood() {
    let state = frontier("red 0-1\nbase 0\nspires 4\nred rank1 0\nstore 0 9 0");
    let side = Side::Red;
    for (at, acted) in [(2, true), (4, false)] {
        let (next, events) = apply(&state, Command::Beyond { base: 0, at }).unwrap();
        let mut wanted = vec![Event::Claimed { at, side, before: None }];
        wanted.extend((!acted).then_some(Event::Cleared { at, cover: Cover::Spires }));
        wanted.push(Event::Made { at, what: Purchase::Unit, side });
        assert_eq!(events, wanted);
        let tile = next.tiles[at];
        assert_eq!((tile.side, tile.cover), (Some(side), Cover::Empty));
        assert_eq!(tile.unit, Some(unit(side, Rank::One, 0, acted)));
        assert_eq!(next.stores[&0].ore, 7);
        assert_eq!(!reach(&next, at).is_empty(), !acted);
    }
}

#[test]
fn r_unit_01_only_nobodys_open_land_beside_the_realm_that_pays() {
    let state = frontier("red 0 1 4 7\nyellow 2\nbase 0\ntower 5\nyellow rank1 8\nstore 0 1 0");
    let refused = |state: &State, base, at| apply(state, Command::Beyond { base, at }).err();
    assert_eq!(refused(&state, 0, 99), Some(Refusal::NoSuchTile));
    assert_eq!(refused(&state, 0, 30), Some(Refusal::NotLand));
    assert_eq!(refused(&state, 1, 9), Some(Refusal::NoBase));
    assert_eq!(refused(&state, 40, 9), Some(Refusal::NoBase));
    // Own land, land of a rival, land that touches nothing of red.
    for at in [1, 2, 6] {
        assert_eq!(refused(&state, 0, at), Some(Refusal::OutOfRange), "{at}");
    }
    assert_eq!(refused(&state, 0, 5), Some(Refusal::Forbidden), "nobody's tower");
    assert_eq!(refused(&state, 0, 8), Some(Refusal::Forbidden), "a unit of yellow");
    assert_eq!(refused(&state, 0, 9), None);
    let mut poor = state.clone();
    poor.stores.insert(0, Store::default());
    assert_eq!(refused(&poor, 0, 9), Some(Refusal::CannotAfford { price: 1, ore: 0 }));
    let beyond: Vec<Command> =
        legal(&state).into_iter().filter(|c| matches!(c, Command::Beyond { .. })).collect();
    let open = |&at: &TileId| refused(&state, 0, at).is_none();
    let all: Vec<Command> =
        (0..state.tiles.len()).filter(open).map(|at| Command::Beyond { base: 0, at }).collect();
    assert_eq!(beyond, all);
}

/// 1 lies between two realms of red: either can pay, and they join.
#[test]
fn r_unit_01_the_base_that_was_chosen_pays_and_realms_join() {
    let state = frontier("red 0 5\nbase 0@1 5@0\nstore 0 5 1\nstore 5 9 2\nred rank1 5");
    let commands: Vec<Command> = [0, 5].map(|base| Command::Beyond { base, at: 1 }).into();
    let all = legal(&state);
    assert!(all.windows(2).any(|pair| pair == commands));
    let side = Side::Red;
    for (command, price) in commands.into_iter().zip([1, 2]) {
        let (next, events) = apply(&state, command).unwrap();
        assert_eq!(
            events,
            [
                Event::Claimed { at: 1, side, before: None },
                Event::Joined { at: 5, gone: 0, side },
                Event::Made { at: 1, what: Purchase::Unit, side },
            ]
        );
        assert_eq!(next.stores[&5], Store { ore: 14 - price, energy: 3 });
    }
}

#[test]
fn r_skl_07_r_skl_09_a_new_unit_harvests_and_crosses() {
    // 1 is water between 0 and 4.
    let lines = "planet 3\nsides red yellow\nallow unit\nskills panels crossing drill harvest
        land 0 2 4 40\nred 0\nyellow 40\nbase 0 40\nspires 2 4\nstore 0 1 0";
    let plain = state(lines);
    let over = Command::Beyond { base: 0, at: 2 };
    assert_eq!(apply(&plain, over).err(), Some(Refusal::OutOfRange));
    let mut state = plain;
    state.learnt[Side::Red as usize] = vec![Skill::Panels, Skill::Crossing, Skill::Drill, Skill::Harvest];
    let near = after(&state, Command::Beyond { base: 0, at: 4 });
    assert_eq!((near.stores[&0].ore, near.earned[0]), (2, 2));
    // Over the water it founds a realm of its own, which gets the ore.
    let far = after(&state, over);
    assert_eq!((far.stores[&0].ore, far.stores[&2].ore), (0, 2));
}
