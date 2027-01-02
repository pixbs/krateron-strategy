//! Never to merge: saves and matches as this version writes them, into `.look/old`.

use std::fs;
use std::path::PathBuf;

use rivals::Mind;
use rules::{Command, Free, Logic, Rival, planets};

use crate::match_::{PLAYER, begin};
use crate::place::Shared;
use crate::score::WARES;

const GOOD: Rival = Rival { side: PLAYER, hostility: 50, logic: Logic::Greedy };
/// Sunday, 2027-01-03, 07:00 UTC, and a day.
const SUN: f64 = 1_798_959_600. + 3_600.;
const DAY: f64 = 86_400.;

/// Something that is ready does something it can, at random. `End` when nothing is.
fn follow(game: &crate::match_::Match, random: &mut rules::Random) -> Command {
    use rules::{Event, State, apply, legal};
    let state = game.state();
    let ready = &game.answers().useful;
    let gains = |to: usize| state.tiles[to].side != Some(PLAYER) || state.tiles[to].unit.is_some();
    let dark = |state: &State| {
        rules::forecast(state).events.iter().filter(|event| matches!(event, Event::Dark { .. })).count()
    };
    let mut commands = legal(state);
    commands.retain(|&command| match command {
        Command::Move { from, to } => ready.units.contains(&from) && gains(to),
        Command::Rank(at) => ready.units.contains(&at),
        Command::Learn(..) => true,
        Command::End | Command::Again(..) => false,
        _ => !ready.bases.is_empty() && dark(&apply(state, command).unwrap().0) <= dark(state),
    });
    if commands.is_empty() { Command::End } else { random.pick(&commands) }
}

fn write(name: &str, text: &str) {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.look/old");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(name), text).unwrap();
}

/// Until this turn of the player and so many commands in it, or until somebody has won.
fn play(shared: &mut Shared, turn: u32, more: usize, seed: u32) {
    let game = shared.save.playing.as_mut().unwrap();
    let mut mind = Mind::new(game.state(), GOOD, seed);
    let mut given = 0;
    let mut random = rules::Random(seed as i32);
    while game.winner().is_none() {
        if game.rival().is_some() {
            if game.state().side == PLAYER {
                mind = Mind::new(game.state(), GOOD, seed);
            }
            continue;
        }
        if game.state().turn >= turn && given >= more {
            break;
        }
        let command =
            if game.level() <= 33 { follow(game, &mut random) } else { mind.choose(game.state()) };
        if command == Command::End {
            if game.state().turn >= turn {
                break;
            }
            if game.win().is_none() {
                game.send(command).unwrap();
            }
            mind = Mind::new(game.state(), GOOD, seed);
            continue;
        }
        given += usize::from(game.state().turn >= turn);
        game.send(command).unwrap();
    }
}

fn win(shared: &mut Shared, id: u32, hard: bool) {
    let level = planets().iter().find(|planet| planet.id == id).unwrap();
    for seed in 1..200 {
        assert!(begin(shared, id, hard, false), "{id}");
        play(shared, 60, 0, seed);
        if shared.save.win(level).is_some() {
            return;
        }
    }
    panic!("{id} {hard} is never won");
}

fn keep(name: &str, shared: &Shared) {
    let save = &shared.save;
    write(&format!("{name}.save"), &save.to_string());
    let state = save.playing.as_ref().map(|game| game.state().to_string()).unwrap_or_default();
    write(&format!("{name}.state"), &state);
    let told = format!(
        "coins {} purse {} best {:?} hard {:?} given {:?} found {:?} look {:?} home {:?} bought {:?} done {:?} counts {:?} aside {:?}\nopen {:?}\n",
        save.coins(),
        save.purse(),
        save.best,
        save.hard,
        save.given(),
        save.found(),
        save.look,
        save.home,
        save.bought,
        save.done,
        save.counts,
        save.aside.as_ref().map(|game| (game.level(), game.state().to_string())),
        planets().iter().filter(|planet| save.is_open(planet)).map(|planet| planet.id).collect::<Vec<_>>(),
    );
    write(&format!("{name}.told"), &told);
}

fn buy(shared: &mut Shared, names: &[&str]) {
    for ware in WARES.iter().filter(|ware| names.contains(&ware.name)) {
        assert!(shared.save.buy(ware), "{}", ware.name);
        shared.save.choose(ware.skin);
    }
}

#[test]
fn old_saves() {
    let mut shared = Shared::new(None);
    shared.now = SUN;
    for id in [31, 32, 33, 47, 34, 48, 49, 38, 39, 50] {
        win(&mut shared, id, false);
    }
    win(&mut shared, 31, true);
    win(&mut shared, 47, true);
    buy(&mut shared, &["saucer-units", "keep-planet"]);
    assert!(shared.save.begin_try(SUN));
    play(&mut shared, 3, 1, 3);
    assert!(begin(&mut shared, 51, false, false));
    play(&mut shared, 5, 2, 3);
    keep("half", &shared);

    // Each planet of the map in the middle of a match, with what was found so far.
    let half = shared.save.to_string();
    let ids: Vec<u32> = planets().iter().map(|planet| planet.id).collect();
    for &id in &ids {
        for hard in [false, true] {
            let mut one = Shared::new(Some(&half));
            assert!(begin(&mut one, id, hard, hard));
            play(&mut one, 9, 2, 7);
            keep(&format!("match-{id}{}", if hard { "-hard" } else { "" }), &one);
        }
    }

    for &id in &ids {
        win(&mut shared, id, false);
        win(&mut shared, id, true);
    }
    buy(&mut shared, &["keep-units", "keep-buildings", "shell-buildings"]);
    shared.save.end_try(SUN);
    let free = Free { size: 5, rivals: 2, sharp: 3, planet: 471 };
    shared.set_free(Some(free));
    shared.save.free = free;
    assert!(begin(&mut shared, free.number(), false, false));
    play(&mut shared, 6, 2, 3);
    keep("all", &shared);
    let all = shared.save.to_string();
    for (at, number) in
        (0..24).map(|at| (at, (4 + at % 3, 1 + at / 3 % if at % 3 == 0 { 2 } else { 3 }, 1 + at / 8 % 3)))
    {
        let free = Free { size: number.0, rivals: number.1, sharp: number.2, planet: 100 + 37 * at };
        let mut one = Shared::new(Some(&all));
        one.set_free(Some(free));
        one.save.free = free;
        assert!(begin(&mut one, free.number(), false, at % 2 == 1), "{}", free.number());
        play(&mut one, 9, 2, 7);
        keep(&format!("free-{}", free.number()), &one);
    }
    for week in 0..6 {
        let mut one = Shared::new(Some(&all));
        one.save.aside = None;
        assert!(one.save.begin_try(SUN + f64::from(week) * 7. * DAY + DAY));
        play(&mut one, 9, 2, 7);
        keep(&format!("week-{week}"), &one);
    }
}
