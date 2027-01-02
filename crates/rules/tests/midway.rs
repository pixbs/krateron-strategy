//! What a level lets happen between its start and its end: R-MID-01 to R-MID-07.

use rules::*;

const RED: Side = Side::Red;
const BLUE: Side = Side::Blue;

const PLACE: &str = "level 1\nplanet 2\nland 0-15\nspread 0\nallow unit\nred 0-1 3\nblue 10-11\nbase 0 10\n\
    spires 4\nred rank2 3\nrival blue still hostility 0\ngoal land 100 turns 9\n\
    when tile 5 taken clear 0 4\nwhen tile 5 taken ore red 5\n\
    when round 2 give blue 2 3 8\nwhen round 2 blue rank1 2\n\
    wave 3 blue rank2 0 9\n\
    when land 50 tower 1 4\nwhen land 50 energy red 3\nwhen land 50 fog off\nwhen land 50 colours ash\n\
    when base 10 falls spires 13 14 11\n\
    when round 9\n";

fn place() -> State {
    read_levels(PLACE).unwrap().remove(0).first
}

/// What comes of a command behind the first thing that happens midway.
fn midway(state: &State, command: Command) -> (State, Vec<Event>) {
    let (next, mut events) = apply(state, command).unwrap();
    assert_eq!(next.to_string().parse().as_ref(), Ok(&next));
    let at = events.iter().position(|event| matches!(event, Event::Midway { .. }));
    (next, at.map_or(Vec::new(), |at| events.split_off(at)))
}

fn claimed(at: TileId, side: Side) -> Event {
    Event::Claimed { at, side, before: None }
}

#[test]
fn a_tile_that_is_taken_opens_the_way_and_fills_the_store_once() {
    let first = place();
    let ore = first.stores[&0].ore;
    let (next, events) = midway(&first, Command::Move { from: 3, to: 5 });
    assert_eq!(events, [Event::Midway { nth: 0 }, Event::Cleared { at: 4, cover: Cover::Spires }]);
    assert_eq!((next.stores[&0].ore, next.tiles[4].cover), (ore + 5, Cover::Empty));
    // The base stays where it is, and the next command brings nothing more.
    assert_eq!(next.tiles[0].cover, Cover::Base);
    assert_eq!(midway(&next, Command::End).1, []);
}

#[test]
fn a_round_brings_land_with_a_base_and_then_a_wave() {
    let (next, none) = midway(&place(), Command::End);
    assert_eq!(none, []);
    // Nobody is told before.
    assert!(!forecast(&next).events.iter().any(|event| matches!(event, Event::Midway { .. })));
    let (next, events) = midway(&next, Command::End);
    let unit = |at| Event::Made { at, what: Purchase::Unit, side: BLUE };
    assert_eq!(
        events,
        [
            Event::Midway { nth: 1 },
            claimed(2, BLUE),
            unit(2),
            // Not under the unit, and the tile of a red unit stays red.
            claimed(8, BLUE),
            Event::BaseFounded { at: 8, side: BLUE },
        ]
    );
    assert_eq!((next.turn, next.side, next.tiles[3].side), (1, RED, Some(RED)));
    let (next, _) = midway(&next, Command::End);
    let (next, events) = midway(&next, Command::End);
    let rank = Event::Ranked { at: 9, rank: Rank::Two, side: BLUE };
    assert_eq!(events, [Event::Midway { nth: 2 }, claimed(9, BLUE), unit(9), rank]);
    assert_eq!(next.tiles[9].unit.map(|unit| (unit.rank, unit.acted)), Some((Rank::Two, false)));
    assert_eq!(next.tiles[0].cover, Cover::Base);
}

#[test]
fn a_wave_is_known_a_round_before_and_a_unit_keeps_it_out() {
    let end = |state: &State| apply(state, Command::End).unwrap().0;
    let first = place();
    assert_eq!(coming(&first), []);
    let next = end(&end(&first));
    // The base of red on 0 has no room for it.
    assert_eq!(coming(&next), [(9, BLUE, Rank::Two)]);
    let mut held = next.clone();
    held.tiles[9].side = Some(RED);
    held.tiles[9].unit = held.tiles[5].unit.or(first.tiles[3].unit);
    assert_eq!(coming(&held), []);
    assert_eq!(end(&end(&held)).tiles[9].side, Some(RED));
    assert_eq!(coming(&end(&end(&next))), [], "it stands there");
}

#[test]
fn who_sleeps_is_known_from_the_start_and_a_unit_on_the_tile_keeps_him_out() {
    let end = |state: &State| apply(state, Command::End).unwrap().0;
    let text = PLACE.replace("when round 2", "when land 90 or round 2");
    let first = read_levels(&text).unwrap().remove(0).first;
    assert_eq!(sleepers(&place()), [], "a surprise stays one");
    assert_eq!(sleepers(&first), [(2, BLUE, Rank::One)]);
    let mut held = first.clone();
    held.tiles[2].unit = first.tiles[3].unit;
    assert_eq!(sleepers(&held), []);
    let awake = end(&end(&first));
    assert_eq!((sleepers(&awake), awake.tiles[2].unit.is_some()), (vec![], true));
}

#[test]
fn who_still_has_a_base_after_so_many_rounds_wins() {
    let text = PLACE.replace("goal land 100 turns 9", "goal hold 3");
    let level = read_levels(&text).unwrap().remove(0);
    assert_eq!(level.par, Some(4));
    assert!(read_levels(&format!("{text}par 9\n")).is_err());
    let end = |state: &State| apply(state, Command::End).unwrap().0;
    let mut state = level.first;
    for round in 0..3 {
        assert_eq!((state.turn, forecast(&state).wins), (round, false));
        state = end(&end(&state));
    }
    assert!(forecast(&state).wins);
    assert_eq!(go_on(&state).0.winner, None);
    assert_eq!(end(&state).winner, Some(RED));
    // A rival wins with the land, as where ore or energy wins.
    for tile in state.tiles.iter_mut().filter(|tile| tile.land && tile.side.is_none()) {
        tile.side = Some(BLUE);
    }
    let blue = State { side: BLUE, turn: 1, streak: [0, 0, 0, 2], ..state };
    assert_eq!(end(&blue).winner, Some(BLUE));
}

#[test]
fn land_and_a_fallen_base_let_something_happen_too() {
    let mut state = place();
    for at in [6, 7, 8, 9] {
        state.tiles[at].side = Some(RED);
    }
    state.tiles[9].unit = state.tiles[3].unit.take();
    // The eighth of 16 tiles is the base of blue.
    let energy = state.stores[&0].energy;
    let (next, events) = midway(&state, Command::Move { from: 9, to: 10 });
    assert_eq!(
        events,
        [
            Event::Midway { nth: 3 },
            Event::Made { at: 1, what: Purchase::Tower, side: RED },
            Event::Midway { nth: 4 },
            Event::Spread { from: 13, to: 13 },
            Event::Spread { from: 14, to: 14 },
        ]
    );
    assert_eq!((next.stores[&0].energy, &next.happened[..]), (energy + 3, &[3, 4][..]));
    // Once somebody has won nothing happens any more.
    let wins = State { goal: Goal::Land { percent: 50, turns: 1 }, happened: Vec::new(), ..next };
    let (over, events) = midway(&wins, Command::End);
    assert_eq!((over.winner, events), (Some(RED), Vec::new()));
}

#[test]
fn a_rival_without_land_comes_midway_and_nobody_has_won_before() {
    let text = "level 1\nplanet 2\nland 0-15\nspread 0\nallow unit\nred 0-1 3\nbase 0\nred rank1 3\n\
                rival blue still hostility 0\ngoal land 100 turns 9\nwhen land 50 or round 3 give blue 12 13\n";
    let mut state = read_levels(text).unwrap().remove(0).first;
    for turn in 1..3 {
        state = apply(&state, Command::End).unwrap().0;
        assert_eq!((state.turn, state.side, state.winner), (turn, RED, None));
    }
    assert_eq!(living(&state), [RED, BLUE]);
    state = apply(&state, Command::End).unwrap().0;
    assert_eq!((state.side, state.winner), (BLUE, None));
    // Without that line he has to have a base.
    let wrong = read_levels(&text.replace("give blue 12 13", "spires 12")).unwrap_err().to_string();
    assert!(wrong.ends_with("this level has no base for Blue"), "{wrong}");
}
