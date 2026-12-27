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
    assert_eq!(useful(&ranks), Useful { units: vec![1, 2], bases: vec![2] });
    assert_eq!(price(&ranks, Purchase::Rank2, 1), Some(2));
    assert_eq!(needs(&ranks, 3, Side::Yellow), Some(Rank::Three));
    assert_eq!(needs(&ranks, 4, Side::Yellow), None);
}
