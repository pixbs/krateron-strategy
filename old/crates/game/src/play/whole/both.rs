// Thrown away again: what 1.5.0 makes of a save of 2.0.0.
use std::fs;

use rules::{Free, planets};

use super::*;
use crate::match_::{begin, find};
use crate::score::WARES;
use crate::{Game, speak, week};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../.look/both/");

fn put(name: &str, text: &str) {
    fs::write(format!("{DIR}{name}"), text).unwrap();
}

fn get(name: &str) -> String {
    fs::read_to_string(format!("{DIR}{name}")).unwrap()
}

fn run(game: &mut Match, seed: u32, most: u32) {
    while game.state().winner.is_none() && game.state().turn < most {
        let mut mind = Mind::new(game.state(), GOOD, seed);
        for _ in 0..200 {
            let command = mind.choose(game.state());
            if game.send(command).is_err() {
                game.send(Command::End).unwrap();
                break;
            }
            if command == Command::End || game.state().winner.is_some() {
                break;
            }
        }
        while game.win().is_none() && game.state().side != PLAYER && game.state().winner.is_none() {
            if game.rival().is_none() {
                break;
            }
        }
    }
}

/// Plays it until it is won, or not at all.
fn win(shared: &mut Shared, id: u32, hard: bool) -> bool {
    for seed in 1..8 {
        assert!(begin(shared, id, hard, false), "{id}");
        let mut game = shared.save.playing.take().unwrap();
        run(&mut game, seed, 45);
        if game.state().winner == Some(PLAYER) {
            shared.save.playing = Some(game);
            let level = find(&shared.levels, id).unwrap().clone();
            shared.save.win(&level).unwrap();
            return true;
        }
    }
    false
}

/// Lines of the one that the other has not.
fn lacks(before: &str, after: &str) -> Vec<String> {
    let keys = ["favour ", "swift ", "intact ", "sky ", "bought ", "best ", "hard ", "week ", "count "];
    let mut blocks = Vec::new();
    let mut lines = before.lines();
    while let Some(line) = lines.next() {
        if line.starts_with("won ") {
            let state: Vec<&str> = lines.by_ref().take_while(|line| *line != ".").collect();
            blocks.push(format!("{line}\n{}\n.", state.join("\n")));
        } else if keys.iter().any(|key| line.starts_with(key)) {
            blocks.push(line.to_string());
        }
    }
    let after = format!("\n{after}");
    let mut all: Vec<String> = blocks
        .into_iter()
        .filter(|block| !after.contains(&format!("\n{block}\n")))
        .map(|block| block.lines().next().unwrap().to_string())
        .collect();
    for key in ["found ", "heard ", "done ", "days "] {
        let words = |text: &str| -> Vec<String> {
            let line = text.lines().find_map(|line| line.strip_prefix(key).map(String::from));
            line.iter().flat_map(|line| line.split(' ')).map(String::from).collect()
        };
        let there = words(&after);
        all.extend(words(before).into_iter().filter(|word| !there.contains(word)).map(|word| format!("{key}{word}")));
    }
    all
}

/// Taps whatever there is.
fn wander(text: &str, screen: Screen, seed: i32, taps: u32) -> String {
    let mut game = Game::new(Some(text));
    game.input(Input::Screen(screen));
    game.time(week::SHOWN);
    let (mut random, mut kept) = (Random(seed), text.to_string());
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..taps {
        for _ in 0..5 {
            if let Some(save) = game.frame(0.4).save {
                kept = save;
            }
        }
        let controls = game.controls();
        let open: Vec<usize> = (0..controls.len())
            .filter(|i| controls[*i].on && !["Start anew", "Talks anew", "Everything anew"].contains(&controls[*i].name.as_str()))
            .collect();
        if !open.is_empty() {
            let at = random.pick(&open);
            seen.insert(controls[at].name.clone());
            game.input(Input::Control(at));
        }
    }
    println!("TAPPED {} things: {}", seen.len(), seen.iter().take(40).cloned().collect::<Vec<_>>().join(", "));
    kept
}

const NAMES: [&str; 15] = [
    "0", "1", "2", "3", "4", "sky1", "sky2", "sky3", "sky4", "sky5", "sky6", "sky7", "sky8", "sky9", "sky10",
];

#[test]
#[ignore]
fn both_b() {
    speak("en");
    // It has played by itself before.
    let mut kept = campaign(PHONE, &[31, 32]);
    for (nth, name) in NAMES.into_iter().enumerate() {
        let mut game = Game::new(Some(&kept));
        game.input(Input::Screen(PHONE));
        game.time(week::SHOWN + 86_400. * nth as f64);
        let there = get(&format!("a-{name}.txt"));
        game.join(&there);
        let took = game.shared.save.sent();
        let lost = lacks(&there, &took);
        println!("TOOK {name}: lacks {}: {}", lost.len(), lost.iter().take(12).cloned().collect::<Vec<_>>().join(" | "));
        let save = &game.shared.save;
        println!("  coins {} purse {} later lines {} found {:?} won {}", save.coins(), save.purse(), save.later.lines.len(), save.later.found, save.later.won.len());
        for _ in 0..30 {
            game.frame(0.2);
        }
        // Played on.
        let shared = &mut game.shared;
        let now = shared.now;
        let next = planets().iter().find(|one| shared.save.is_open(one) && !shared.save.has_won(one)).map(|one| one.id);
        let hard = planets().iter().filter(|one| one.hard.is_some() && !shared.save.hard.contains_key(&one.id)).map(|one| one.id).next();
        for (id, hard) in next.map(|id| (id, false)).into_iter().chain(hard.map(|id| (id, true))) {
            println!("  WON {id} hard {hard}: {}", win(shared, id, hard));
        }
        if let Some(free) = Free::of(4_110_003).filter(|_| shared.save.given().contains(&"free")) {
            shared.levels.push(free.level());
            println!("  FREE {}", win(shared, free.number(), false));
        }
        if shared.save.begin_try(now) {
            let mut match_ = shared.save.playing.take().unwrap();
            run(&mut match_, 1, 40);
            shared.save.playing = Some(match_);
            println!("  TRIED {:?}", shared.save.end_try(now));
        }
        for ware in &WARES {
            if shared.save.buy(ware) {
                println!("  BOUGHT {}", ware.name);
                break;
            }
        }
        let lost = lacks(&there, &game.shared.save.sent());
        println!("  after playing lacks {}: {}", lost.len(), lost.iter().take(12).cloned().collect::<Vec<_>>().join(" | "));
        // The app is closed and opened again.
        kept = game.shared.save.to_string();
        let mut game = Game::new(Some(&kept));
        game.join(&there);
        let sent = game.progress();
        println!("  WRITES {name}: {}, size {}", sent.is_some(), game.shared.save.sent().len());
        put(&format!("b-{name}.txt"), &game.shared.save.sent());
        put(&format!("b-{name}-local.txt"), &kept);
    }
}

#[test]
#[ignore]
fn both_w() {
    speak("en");
    let desktop = Screen { width: 1440, height: 900, density: 1.0, covered: [0.0; 4] };
    for name in ["2", "4", "sky10"] {
        for (screen, seed) in [(PHONE, 1), (desktop, 2), (PHONE, 3)] {
            let kept = wander(&get(&format!("b-{name}-local.txt")), screen, seed, 700);
            let lost = lacks(&get(&format!("a-{name}.txt")), &kept);
            println!("WANDERED {name}: lacks {}: {}", lost.len(), lost.iter().take(12).cloned().collect::<Vec<_>>().join(" | "));
        }
    }
}

#[test]
#[ignore]
fn both_d() {
    for name in ["3", "sky10"] {
        let mut game = Game::new(Some(&get(&format!("b-{name}-local.txt"))));
        game.join(&get(&format!("d-{name}.txt")));
        let now = game.progress();
        println!("WRITES {name} {}", now.is_some());
        put(&format!("e-{name}.txt"), &now.map_or(get(&format!("d-{name}.txt")), |now| now.text));
    }
}

#[test]
#[ignore]
fn both_f() {
    speak("en");
    let mut kept = campaign(PHONE, &[31, 32]);
    for name in NAMES {
        let mut game = Game::new(Some(&kept));
        game.join(&get(&format!("t-{name}.txt")));
        kept = game.shared.save.to_string();
    }
    let mut shared = Shared::new(Some(&kept));
    for id in [31, 33, 47] {
        assert!(!shared.save.hard.contains_key(&id) && win(&mut shared, id, true), "{id}");
    }
    let kept = Shared::new(Some(&shared.save.to_string())).save;
    println!("OWN coins {} of which hard {}", kept.coins(), kept.hard.len());
    put("1.5-sent.txt", &kept.sent());
}
