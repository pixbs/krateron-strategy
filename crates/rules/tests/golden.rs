//! Replays the logs in `tests/golden` of the repo. They keep the old words, this file translates them.

use std::collections::BTreeMap;
use std::thread;

use rivals::{Mind, scores};
use rules::*;
use serde_json::{Value, json};

fn read(path: &str) -> Value {
    let path = format!("{}/../../tests/golden/{path}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap()
}

fn games() -> Vec<Value> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/golden/games");
    let mut names: Vec<_> =
        std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    names.sort();
    names.iter().map(|name| read(&format!("games/{}", name.to_str().unwrap()))).collect()
}

fn list(value: &Value) -> &Vec<Value> {
    value.as_array().unwrap()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn number(value: &Value) -> i32 {
    value.as_i64().unwrap().try_into().unwrap()
}

fn four(value: &Value) -> [i32; 4] {
    std::array::from_fn(|i| number(&value[i]))
}

fn count(value: &Value) -> [u32; 4] {
    four(value).map(|n| n.try_into().unwrap())
}

fn side(letter: char) -> Side {
    Side::ALL["RYGB".find(letter).unwrap()]
}

fn tile(code: &str) -> Tile {
    let mut tile = Tile { land: false, side: None, cover: Cover::Empty, base_born: None, unit: None };
    if code == "~" {
        return tile;
    }
    let acted = code.ends_with('!');
    let code = code.trim_end_matches('!');
    let mut letters = code.chars();
    tile.land = true;
    tile.side = letters.next().filter(|&c| c != '.').map(side);
    tile.cover = match letters.next().unwrap() {
        'E' => Cover::Empty,
        'F' => Cover::Panels,
        'O' => Cover::Spires,
        'T' => Cover::Drill,
        'C' => Cover::Base,
        other => panic!("cover {other}"),
    };
    let rest = letters.as_str();
    let (base, unit) = rest.split_at(rest.find(['p', 'w', 'k']).unwrap_or(rest.len()));
    tile.base_born = (!base.is_empty()).then(|| base.parse().unwrap());
    tile.unit = (!unit.is_empty()).then(|| Unit {
        rank: match &unit[..1] {
            "p" => Rank::One,
            "w" => Rank::Two,
            _ => Rank::Three,
        },
        side: side(unit.chars().nth(1).unwrap()),
        born: unit[2..].parse().unwrap(),
        acted,
        ember: false,
    });
    tile
}

fn store(value: &Value) -> Store {
    Store { ore: number(&value[0]), energy: number(&value[1]) }
}

/// A full state or a step: what is missing stays as it was.
fn patch(state: &mut State, value: &Value) {
    for (key, value) in value.as_object().unwrap() {
        match key.as_str() {
            "tiles" if value.is_string() => {
                state.tiles.clear();
                for word in text(value).split(' ') {
                    let (code, times) = word.split_once('*').unwrap_or((word, "1"));
                    let times: usize = times.parse().unwrap();
                    state.tiles.extend(std::iter::repeat_n(tile(code), times));
                }
            }
            "tiles" => {
                for (at, code) in value.as_object().unwrap() {
                    state.tiles[at.parse::<TileId>().unwrap()] = tile(text(code));
                }
            }
            "purse" => {
                for (at, value) in value.as_object().unwrap() {
                    let at = at.parse().unwrap();
                    match value.is_null() {
                        true => state.stores.remove(&at),
                        false => state.stores.insert(at, store(value)),
                    };
                }
            }
            "turn" => state.turn = number(value) as u32,
            "side" => state.side = side(text(value).chars().next().unwrap()),
            "killed" => state.taken = count(value),
            "lost" => state.lost = count(value),
            "gold" => state.earned = four(value),
            "streak" => state.streak = count(value),
            "winner" => state.winner = value.as_str().map(|s| side(s.chars().next().unwrap())),
            "rng" => state.random = Random(number(value)),
            "c" | "legal" | "stars" | "hungry" => {}
            other => panic!("unknown field {other}"),
        }
    }
}

fn first(game: &Value) -> State {
    let settings = &game["settings"];
    let mut state = State {
        midway: Default::default(),
        happened: Vec::new(),
        n: number(&game["n"]) as usize,
        tiles: Vec::new(),
        stores: BTreeMap::new(),
        turn: 0,
        side: Side::Red,
        sides: text(&settings["sides"]).chars().map(side).collect(),
        people: vec![Side::Red],
        allow: vec![Purchase::Unit, Purchase::Rank2, Purchase::Rank3, Purchase::Panels, Purchase::Drill],
        skills: Vec::new(),
        own_skills: Default::default(),
        learnt: Default::default(),
        again: BTreeMap::new(),
        spires: number(&settings["forest"]) as u32,
        goal: Goal::Land {
            percent: number(&settings["majority"][0]) as u32,
            turns: number(&settings["majority"][1]) as u32,
        },
        taken: [0; 4],
        lost: [0; 4],
        earned: [0; 4],
        streak: [0; 4],
        since: 0,
        shut: false,
        winner: None,
        random: Random(0),
        fog: None,
    };
    patch(&mut state, &game["start"]);
    state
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

fn old(command: &Command) -> String {
    match command {
        Command::Move { from, to } => format!("m {from} {to}"),
        Command::Unit(at) => format!("p {at}"),
        Command::Beyond { base, at } => format!("p {at} {base}"),
        Command::Rank(at) => format!("u {at}"),
        Command::Panels(at) => format!("f {at}"),
        Command::Drill(at) => format!("t {at}"),
        Command::Tower(_) | Command::High(_) => unreachable!("the old game has no towers"),
        Command::Learn(..) | Command::Again(_) | Command::Barter(_) => {
            unreachable!("the old game has no skills")
        }
        Command::End => "e".into(),
    }
}

/// FNV-1a.
fn hash(text: &str) -> String {
    let step = |hash: u32, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    format!("{:08x}", text.bytes().fold(0x811c_9dc5, step))
}

fn all_legal(state: &State) -> Value {
    let legal: Vec<String> = legal(state).iter().map(old).collect();
    json!([legal.len(), hash(&legal.join(","))])
}

fn check_legal(state: &State, step: &Value, place: &str) {
    assert_eq!(all_legal(state), step["legal"], "{place}: legal");
}

/// The word of a refusal in the logs.
fn reason(refusal: Refusal) -> String {
    match refusal {
        Refusal::CannotAfford { price, ore } => format!("CannotAfford {price} {ore}"),
        Refusal::NoBase => "NoCapital".into(),
        reason => format!("{reason:?}"),
    }
}

/// The drills an ended turn left without energy.
fn hungry(events: &[Event]) -> Vec<TileId> {
    let idle = |event: &Event| if let Event::Idle { at, .. } = event { Some(*at) } else { None };
    events.iter().filter_map(idle).collect()
}

/// The tiles that have anything legal: the old game's hint.
fn stars(state: &State) -> Value {
    let (mut units, mut bases) = (Vec::new(), Vec::new());
    for command in legal(state) {
        match command {
            Command::Move { from: at, .. } | Command::Rank(at) => units.push(at),
            Command::Unit(at) | Command::Panels(at) | Command::Drill(at) => {
                bases.extend(realm(state, at).unwrap().base);
            }
            Command::Beyond { base, .. } => bases.push(base),
            Command::Tower(_) | Command::High(_) => unreachable!("the old game has no towers"),
            Command::Learn(..) | Command::Again(_) | Command::Barter(_) => {
                unreachable!("the old game has no skills")
            }
            Command::End => {}
        }
    }
    bases.sort_unstable();
    units.dedup();
    bases.dedup();
    json!([units, bases])
}

fn check_stars(state: &State, step: &Value, place: &str) {
    assert_eq!(stars(state), step["stars"], "{place}: stars");
}

#[test]
fn boards() {
    let boards = read("boards.json");
    for n in 2..=12 {
        let rows: Vec<String> = (0..10 * n * n + 2)
            .map(|at| neighbours(n, at).iter().map(TileId::to_string).collect::<Vec<_>>().join(" "))
            .collect();
        assert_eq!(hash(&rows.join(",")), text(&boards["hash"][format!("{n:02}")]), "n = {n}");
    }
}

#[test]
fn games_and_refusals() {
    let refused = read("refused.json");
    let (mut commands, mut refusals) = (0, 0);
    for game in games() {
        let id = text(&game["id"]);
        let mut state = first(&game);
        check_legal(&state, &game, id);
        check_stars(&state, &game, id);
        let refuse = |state: &State, done: usize| {
            let here = |line: &&Value| text(&line[0]) == id && number(&line[1]) as usize == done;
            let mut tried = 0;
            for line in list(&refused).iter().filter(here) {
                let refusal = apply(state, command(text(&line[2]))).unwrap_err();
                assert_eq!(reason(refusal), text(&line[3]), "{line}");
                tried += 1;
            }
            tried
        };
        refusals += refuse(&state, 0);
        for (i, step) in list(&game["steps"]).iter().enumerate() {
            let place = format!("{id} step {} {}", i + 1, step["c"]);
            let mut wanted = state.clone();
            patch(&mut wanted, step);
            let (next, events) = apply(&state, command(text(&step["c"]))).expect(&place);
            // The logs do not know it.
            wanted.since = next.since;
            assert_eq!(next, wanted, "{place}");
            assert_eq!(next.to_string().parse(), Ok(wanted), "{place}: as text");
            check_legal(&next, step, &place);
            if step["c"] == "e" {
                check_stars(&next, step, &place);
                let wanted = step.get("hungry").cloned().unwrap_or(json!([]));
                assert_eq!(json!(hungry(&events)), wanted, "{place}: idle drills");
            }
            state = next;
            commands += 1;
            refusals += refuse(&state, i + 1);
        }
    }
    assert_eq!((commands, refusals), (1756, 227));
}

/// The rival of a side in a match of `ai.json`, and its seed.
fn bot(game: &Value, side: Side) -> (Rival, u32) {
    let bot = &game["bots"][side as usize];
    let rival = Rival { side, hostility: number(&bot["hostility"]) as u32, logic: Logic::Greedy };
    (rival, number(&bot["seed"]) as u32)
}

#[test]
fn rival_matches() {
    let matches = read("ai.json");
    let replay = |game: &Value| {
        let mut state = first(game);
        let bot = |side| bot(game, side);
        let found: Vec<_> =
            scores(&state, bot(state.side).0).iter().map(|(c, score)| (old(c), *score)).collect();
        let wanted: Vec<_> = list(&game["first"])
            .iter()
            .map(|line| (text(&line[0]).to_string(), line[1].as_i64().unwrap()))
            .collect();
        assert_eq!(found, wanted);
        let mind = |state: &State| Mind::new(state, bot(state.side).0, bot(state.side).1);
        let mut thinks = mind(&state);
        let mut commands = 0;
        for (i, wanted) in text(&game["commands"]).split(',').enumerate() {
            let command = thinks.choose(&state);
            assert_eq!(old(&command), wanted, "command {i}");
            state = apply(&state, command).unwrap().0;
            if command == Command::End {
                thinks = mind(&state);
            }
            commands += 1;
        }
        let mut end = state.clone();
        patch(&mut end, &game["end"]);
        assert_eq!(state, end);
        commands
    };
    let commands: usize = thread::scope(|scope| {
        let runs: Vec<_> = list(&matches).iter().map(|game| scope.spawn(|| replay(game))).collect();
        runs.into_iter().map(|run| run.join().unwrap()).sum()
    });
    assert_eq!(commands, 2650);
}

fn letter(side: Option<Side>) -> char {
    side.map_or('.', |side| b"RYGB"[side as usize] as char)
}

/// What `tile` reads.
fn code(tile: &Tile) -> String {
    if !tile.land {
        return "~".into();
    }
    let cover = match tile.cover {
        Cover::Empty => 'E',
        Cover::Panels => 'F',
        Cover::Spires => 'O',
        Cover::Drill => 'T',
        Cover::Base => 'C',
        Cover::Tower | Cover::High => unreachable!("the old game has no towers"),
    };
    let born = tile.base_born.map_or(String::new(), |born| born.to_string());
    let unit = tile.unit.map_or(String::new(), |unit| {
        let rank = ["p", "w", "k"][unit.rank as usize - 1];
        format!("{rank}{}{}{}", letter(Some(unit.side)), unit.born, if unit.acted { "!" } else { "" })
    });
    format!("{}{cover}{born}{unit}", letter(tile.side))
}

fn full(state: &State) -> Value {
    let codes: Vec<String> = state.tiles.iter().map(code).collect();
    let run = |run: &[String]| match run.len() {
        1 => run[0].clone(),
        times => format!("{}*{times}", run[0]),
    };
    let tiles: Vec<String> = codes.chunk_by(|a, b| a == b).map(run).collect();
    let purse: BTreeMap<_, _> =
        state.stores.iter().map(|(at, s)| (at.to_string(), [s.ore, s.energy])).collect();
    json!({
        "tiles": tiles.join(" "), "purse": purse, "turn": state.turn, "side": letter(Some(state.side)).to_string(),
        "killed": state.taken, "lost": state.lost, "gold": state.earned, "streak": state.streak,
        "winner": state.winner.map(|side| letter(Some(side)).to_string()), "rng": state.random.0,
    })
}

/// A step: only what the command changed.
fn change(before: &State, after: &State) -> Value {
    let (old, mut step) = (full(before), full(after));
    let fields = step.as_object_mut().unwrap();
    fields.retain(|key, value| *value != old[key]);
    let tiles = (0..after.tiles.len()).filter(|&at| before.tiles[at] != after.tiles[at]);
    let tiles: BTreeMap<_, _> = tiles.map(|at| (at.to_string(), code(&after.tiles[at]))).collect();
    if !tiles.is_empty() {
        fields.insert("tiles".into(), json!(tiles));
    }
    let bases = before.stores.keys().chain(after.stores.keys());
    let paid = bases.filter(|base| before.stores.get(base) != after.stores.get(base));
    let purse: BTreeMap<_, _> =
        paid.map(|at| (at.to_string(), after.stores.get(at).map(|s| [s.ore, s.energy]))).collect();
    if !purse.is_empty() {
        fields.insert("purse".into(), json!(purse));
    }
    step
}

fn write(path: &str, text: String) {
    std::fs::write(format!("{}/../../tests/golden/{path}", env!("CARGO_MANIFEST_DIR")), text).unwrap();
}

fn lines(values: &[Value]) -> String {
    let lines: Vec<String> = values.iter().map(Value::to_string).collect();
    format!("[\n{}\n]", lines.join(",\n"))
}

/// Plays the games of the logs once more by the rules of now and writes down what comes of it. A command that is
/// refused now gives way to a purchase on new land, or falls away where there is none.
#[test]
#[ignore = "writes the logs anew, for an issue that changes a rule"]
fn write_the_logs() {
    let refused = read("refused.json");
    let mut refusals = Vec::new();
    for mut game in games() {
        let mut state = first(&game);
        (game["legal"], game["stars"]) = (all_legal(&state), stars(&state));
        let mut same = true;
        let mut steps: Vec<Value> = Vec::new();
        let mut refuse = |state: &State, before: usize, done: usize| {
            let here = |line: &&Value| line[0] == game["id"] && number(&line[1]) as usize == before;
            for line in list(&refused).iter().filter(here) {
                if let Err(refusal) = apply(state, command(text(&line[2]))) {
                    refusals.push(json!([line[0], done, line[2], reason(refusal)]));
                }
            }
        };
        refuse(&state, 0, 0);
        for (i, step) in list(&game["steps"]).iter().enumerate() {
            let old_one = command(text(&step["c"]));
            let beyond = || legal(&state).into_iter().find(|c| matches!(c, Command::Beyond { .. }));
            let given = if apply(&state, old_one).is_ok() { Some(old_one) } else { beyond() };
            if let Some(given) = given {
                let (next, events) = apply(&state, given).unwrap();
                let mut new = change(&state, &next);
                (new["c"], new["legal"]) = (json!(old(&given)), all_legal(&next));
                if given == Command::End {
                    new["stars"] = stars(&next);
                    if !hungry(&events).is_empty() {
                        new["hungry"] = json!(hungry(&events));
                    }
                }
                steps.push(new);
                state = next;
            }
            same &= given == Some(old_one);
            refuse(&state, i + 1, steps.len());
        }
        if !same || full(&state) != full(&last(&game)) {
            // They were counted by the old engine.
            game.as_object_mut().unwrap().remove("shows");
        }
        let parts = ["id", "kind", "n", "settings", "start", "legal", "stars"];
        let mut parts: Vec<String> = parts.iter().map(|key| format!("\"{key}\":{}", game[key])).collect();
        parts.push(format!("\"steps\":{}", lines(&steps)));
        parts.extend(game.get("shows").map(|shows| format!("\"shows\":{shows}")));
        write(&format!("games/{}.json", text(&game["id"])), format!("{{\n{}\n}}\n", parts.join(",\n")));
    }
    write("refused.json", lines(&refusals) + "\n");

    let mut matches = read("ai.json");
    for game in matches.as_array_mut().unwrap() {
        let mut state = first(game);
        let scores = scores(&state, bot(game, state.side).0);
        let mind = |state: &State| Mind::new(state, bot(game, state.side).0, bot(game, state.side).1);
        let (mut thinks, mut commands) = (mind(&state), Vec::new());
        while state.winner.is_none() && state.turn < 30 {
            let command = thinks.choose(&state);
            commands.push(old(&command));
            state = apply(&state, command).unwrap().0;
            if command == Command::End {
                thinks = mind(&state);
            }
        }
        game["first"] = scores.iter().map(|(command, score)| json!([old(command), score])).collect();
        (game["commands"], game["end"]) = (json!(commands.join(",")), full(&state));
    }
    write("ai.json", lines(matches.as_array().unwrap()) + "\n");
}

/// Where a game of the logs ends.
fn last(game: &Value) -> State {
    let mut state = first(game);
    list(&game["steps"]).iter().for_each(|step| patch(&mut state, step));
    state
}
