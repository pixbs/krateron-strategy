//! The golden games of the old rules, told in the words of these.

use rules::*;
use serde_json::Value;

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/golden/games");

/// The start of a golden game, told in the words of a level. `crates/rules/tests/golden.rs` proves the rest.
fn level(game: &Value) -> Level {
    let word = |c| ["red", "yellow", "green", "blue"]["RYGB".find(c).unwrap()];
    let (settings, start) = (&game["settings"], &game["start"]);
    let sides: Vec<&str> = settings["sides"].as_str().unwrap().chars().map(word).collect();
    let share = &settings["majority"];
    let mut text = format!("planet {}\nsides {}\n", game["n"], sides.join(" "));
    text += &format!("spread {}\ngoal land {} turns {}\n", settings["forest"], share[0], share[1]);
    let side = word(start["side"].as_str().unwrap().chars().next().unwrap());
    text += &format!("turn {} {side}\nrandom {}\n", start["turn"], start["rng"]);
    let mut at = 0;
    for run in start["tiles"].as_str().unwrap().split(' ') {
        let (code, times) = run.split_once('*').unwrap_or((run, "1"));
        for _ in 0..times.parse().unwrap() {
            if code != "~" {
                text += &format!("land {at}\n{}", tile(code, at, word));
            }
            at += 1;
        }
    }
    for (at, store) in start["purse"].as_object().unwrap() {
        text += &format!("store {at} {} {}\n", store[0], store[1]);
    }
    let first = text.parse().unwrap();
    Level { id: 1, title: String::new(), idea: None, rivals: Vec::new(), first, ..campaign().swap_remove(0) }
}

fn tile(code: &str, at: TileId, word: impl Fn(char) -> &'static str) -> String {
    let mut text = String::new();
    let letters: Vec<char> = code.chars().collect();
    if letters[0] != '.' {
        text += &format!("{} {at}\n", word(letters[0]));
    }
    let (base, unit) = code[2..].split_at(code[2..].find(['p', 'w', 'k']).unwrap_or(code.len() - 2));
    match letters[1] {
        'C' => text += &format!("base {at}@{base}\n"),
        'F' => text += &format!("panels {at}\n"),
        'T' => text += &format!("drill {at}\n"),
        'O' => text += &format!("spires {at}\n"),
        _ => {}
    }
    if let Some(rank) = unit.chars().next() {
        let rank = "pwk".find(rank).unwrap() + 1;
        text += &format!("{} rank{rank} {at}@{}\n", word(unit.chars().nth(1).unwrap()), &unit[2..]);
    }
    text
}

fn command(text: &str) -> Command {
    let words: Vec<&str> = text.split(' ').collect();
    let at = |i: usize| words[i].parse().unwrap();
    match words[0] {
        "m" => Command::Move { from: at(1), to: at(2) },
        "p" if words.len() > 2 => Command::Beyond { at: at(1), base: at(2) },
        "p" => Command::Unit(at(1)),
        "u" => Command::Rank(at(1)),
        "f" => Command::Panels(at(1)),
        "t" => Command::Drill(at(1)),
        _ => Command::End,
    }
}

/// The name, the start and the commands of each game.
pub fn games() -> impl Iterator<Item = (String, Level, Vec<Command>)> {
    std::fs::read_dir(FOLDER).unwrap().map(|file| {
        let game: Value =
            serde_json::from_str(&std::fs::read_to_string(file.unwrap().path()).unwrap()).unwrap();
        let steps = game["steps"].as_array().unwrap().iter();
        let commands = steps.map(|step| command(step["c"].as_str().unwrap())).collect();
        (game["id"].as_str().unwrap().to_owned(), level(&game), commands)
    })
}
