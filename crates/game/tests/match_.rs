use game::match_::{Match, PLAYER};
use game::save::{Save, Settings};
use rivals::Mind;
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
    Level { id: 1, title: String::new(), idea: None, line: None, rivals: Vec::new(), first }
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
        "p" => Command::Unit(at(1)),
        "u" => Command::Rank(at(1)),
        "f" => Command::Panels(at(1)),
        "t" => Command::Drill(at(1)),
        _ => Command::End,
    }
}

#[test]
fn undo_leads_back_to_the_start_of_the_turn() {
    let mut taken_back = 0;
    for file in std::fs::read_dir(FOLDER).unwrap() {
        let game: Value =
            serde_json::from_str(&std::fs::read_to_string(file.unwrap().path()).unwrap()).unwrap();
        let mut playing = Match::start(&level(&game));
        let commands: Vec<Command> = game["steps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|step| command(step["c"].as_str().unwrap()))
            .collect();
        for turn in commands.split_inclusive(|&command| command == Command::End) {
            let turn = turn.strip_suffix(&[Command::End]).unwrap_or(turn);
            let mut states = Vec::new();
            for &command in turn {
                states.push(playing.state().clone());
                playing.send(command).unwrap();
            }
            let end = playing.state().clone();
            for state in states.iter().rev() {
                assert!(playing.undo());
                assert_eq!(playing.state(), state, "{}", game["id"]);
                taken_back += 1;
            }
            assert!(!playing.can_undo() && !playing.undo(), "{}: nothing is left", game["id"]);
            turn.iter().for_each(|&command| drop(playing.send(command).unwrap()));
            assert_eq!(playing.state(), &end);
            if playing.state().winner.is_none() {
                playing.send(Command::End).unwrap();
            }
        }
    }
    assert!(taken_back > 1000, "{taken_back}");
}

/// Two rivals that never attack and a goal out of reach: nobody wins.
fn endless() -> Vec<Level> {
    let mut levels = campaign();
    levels.truncate(13);
    let level = &mut levels[12];
    level.first.goal = Goal::Energy(100_000);
    level.rivals.iter_mut().for_each(|rival| rival.hostility = 0);
    levels
}

/// The texts of a match after each command, and the match itself after so many rounds.
struct Played {
    game: Match,
    /// The text, and how many commands the player had given.
    saved: Vec<(String, usize)>,
    /// The player's commands.
    given: Vec<Command>,
}

fn play(level: &Level, rounds: u32) -> Played {
    let me = Rival { side: PLAYER, hostility: 0, logic: Logic::Random };
    let mut game = Match::start(level);
    let (mut saved, mut given) = (Vec::new(), Vec::new());
    let mut mind = Mind::new(game.state(), me, 5);
    while game.state().turn < rounds {
        if game.rival().is_none() {
            let command = mind.choose(game.state());
            game.send(command).unwrap();
            given.push(command);
        } else if game.state().side == PLAYER {
            mind = Mind::new(game.state(), me, 5);
        }
        let save = Save { playing: Some(game), ..Save::default() };
        saved.push((save.to_string(), given.len()));
        game = save.playing.unwrap();
    }
    Played { game, saved, given }
}

#[test]
fn a_saved_match_goes_on_the_same() {
    let levels = endless();
    let Played { game, saved, given } = play(&levels[12], 200);
    let mut moments: Vec<_> = saved.iter().step_by(saved.len() / 12).collect();
    moments.push(saved.last().unwrap());
    for (text, done) in moments {
        let mut again = Save::read(text, &levels).playing.unwrap();
        let mut rest = given[*done..].iter();
        while again.rival().is_some() || rest.next().is_some_and(|&command| again.send(command).is_ok()) {}
        assert_eq!(again.state(), game.state());
        assert_eq!(again.lost(), game.lost());
    }
}

#[test]
fn a_broken_text_costs_only_itself() {
    let levels = endless();
    let Played { game, .. } = play(&levels[12], 2);
    let mut save = Save { playing: Some(game), ..Save::default() };
    save.settings = Settings { sound: false, motion: Some(false), rival: 3 };
    save.won.insert(1, levels[0].first.clone());
    save.won.insert(4, levels[3].first.clone());
    let text = save.to_string();
    let read = Save::read(&text, &levels);
    assert_eq!((read.settings, &read.won), (save.settings, &save.won));
    assert_eq!(read.to_string(), text);

    let start = text.find("match").unwrap();
    for cut in 0..text.len() - 2 {
        let read = Save::read(&text[..cut], &levels);
        assert!(read.playing.is_none(), "cut at {cut}");
        assert!(cut < start || (read.settings, &read.won) == (save.settings, &save.won), "cut at {cut}");
    }
    for bad in ["match 13\nmove 9999 1\n.", "match 13\nmove 1\n.", "match 99\n.", "won 1\nplanet 2\nred 1\n."]
    {
        let read = Save::read(&format!("{}{bad}\n", &text[..start]), &levels);
        assert!(read.playing.is_none(), "{bad}");
        assert_eq!((read.settings, &read.won), (save.settings, &save.won), "{bad}");
    }
    for foreign in ["", "\n.\n.", "{\"sound\": false}", "won\nmatch\n.", "\0\u{ffff} ü"] {
        let read = Save::read(foreign, &levels);
        assert!(read.playing.is_none() && read.won.is_empty() && read.settings == Settings::default());
    }
}

#[test]
fn a_match_answers_for_the_side_to_move() {
    let level = &campaign()[3];
    let game = Match::start(level);
    let (state, answers) = (game.state(), game.answers());
    let list = legal(state);
    for (from, tile) in state.tiles.iter().enumerate() {
        let Some(unit) = tile.unit else {
            assert!(answers.ways(from).is_none());
            continue;
        };
        let ways = answers.ways(from).unwrap();
        let mut all: Vec<TileId> = [&ways.walk[..], &ways.claim, &ways.fight].concat();
        all.sort_unstable();
        assert_eq!(all, reach(state, from));
        for &(to, rank) in &ways.closed {
            assert!(rank > unit.rank && !list.contains(&Command::Move { from, to }));
        }
    }
    for holding in &answers.realms {
        assert_eq!(holding.realm.side, PLAYER);
        assert_eq!(answers.holding(holding.realm.tiles[0]).unwrap().prices, holding.prices);
        assert!(holding.prices.iter().all(|(what, _)| state.allow.contains(what)));
    }
}

/// Yellow takes a unit, and with it the tile it stood on.
#[test]
fn what_was_lost_is_known_until_the_turn_ends() {
    let mut level = campaign()[11].clone();
    level.rivals.clear();
    level.first = "planet 2\nsides red yellow\nspread 0\nland 0-11\nred 0-1\nyellow 2-4\nbase 0 4\n\
                   red rank1 1\nyellow rank2 2\nstore 0 5 5\nstore 4 5 5"
        .parse()
        .unwrap();
    let mut game = Match::start(&level);
    game.send(Command::End).unwrap();
    assert_eq!(game.lost(), &Default::default());
    game.send(Command::Move { from: 2, to: 1 }).unwrap();
    game.send(Command::End).unwrap();
    assert_eq!((&game.lost().units[..], &game.lost().land[..]), (&[1][..], &[1][..]));
    game.send(Command::End).unwrap();
    assert_eq!(game.lost(), &Default::default());
}

#[test]
fn undo_takes_a_new_start_back_until_the_first_turn_ends() {
    let level = &campaign()[1];
    let mut game = Match::start(level);
    game.again(level);
    assert!(!game.can_undo(), "nothing was left behind");
    game.send(Command::End).unwrap();
    let first = legal(game.state())[0];
    game.send(first).unwrap();
    let left = game.state().clone();
    game.again(level);
    assert_eq!(game.state(), &level.first);
    game.send(legal(game.state())[0]).unwrap();
    assert!(game.undo() && game.can_undo() && game.undo());
    assert_eq!(game.state(), &left);
    assert!(game.can_undo(), "the old turn can still be taken back");
    game.again(level);
    game.send(Command::End).unwrap();
    assert!(!game.can_undo());
}

#[test]
fn an_easier_match_stays_easier() {
    let levels = campaign();
    let ore = |game: &Match| game.state().stores.values().map(|store| store.ore).collect::<Vec<_>>();
    let (usual, mut game) = (Match::start(&levels[9]), Match::easier(&levels[9]));
    let more: Vec<i32> = ore(&game).iter().zip(ore(&usual)).map(|(more, usual)| more - usual).collect();
    assert_eq!(more.iter().sum::<i32>(), 5, "only the player gets more: {more:?}");
    let first = ore(&game);
    game.send(legal(game.state())[0]).unwrap();
    let save = Save { playing: Some(game), ..Save::default() };
    let read = Save::read(&save.to_string(), &levels).playing.unwrap();
    assert_eq!(ore(&read), first);
    let mut game = read;
    game.again(&levels[9]);
    assert_eq!(ore(&game), first);
}
