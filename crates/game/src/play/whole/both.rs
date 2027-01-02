// Thrown away again: what 1.5.0 makes of a save of 2.0.0, this side.
use std::fs;

use rules::{Free, Level, planets, sky};

use super::*;
use crate::match_::{begin, find};
use crate::save::Win;
use crate::score::WARES;
use crate::{speak, week};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.look/both/");

fn put(name: &str, text: &str) {
    fs::create_dir_all(DIR).unwrap();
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

/// By the good bot. Where he does not come through the state he has reached is taken as won.
fn win(shared: &mut Shared, id: u32, hard: bool, most: u32) -> Win {
    assert!(begin(shared, id, hard, false), "{id}");
    let mut game = shared.save.playing.take().unwrap();
    run(&mut game, 1, most);
    if game.state().winner != Some(PLAYER) {
        game.force(|state| state.winner = Some(PLAYER));
    }
    shared.save.playing = Some(game);
    let level = find(&shared.levels, id).unwrap().clone();
    shared.save.heard.insert(format!("start{id}"));
    let win = shared.save.win(&level).unwrap();
    shared.save.tell_favours();
    for favour in shared.save.favours() {
        if id % 3 > 0 {
            shared.save.thank_favour(favour);
        }
    }
    win
}

fn all(shared: &mut Shared, until: impl Fn(&Level) -> bool) {
    while let Some(next) =
        planets().iter().find(|one| until(one) && shared.save.is_open(one) && !shared.save.has_won(one))
    {
        win(shared, next.id, false, 30);
        if next.id % 7 == 0 {
            win(shared, next.id, true, 12);
        }
    }
}

fn one_sky(shared: &mut Shared, count: usize) {
    for place in sky::Place::all(shared.save.sky).take(count).collect::<Vec<_>>() {
        win(shared, place.id(), false, 3);
    }
}

fn keep(shared: &Shared, name: &str) {
    put(&format!("a-{name}-local.txt"), &shared.save.to_string());
    put(&format!("a-{name}.txt"), &shared.save.sent());
    println!("SIZE a-{name} {} sky {} purse {}", shared.save.sent().len(), shared.save.sky, shared.save.purse());
}

fn buys(shared: &mut Shared, count: usize) {
    for ware in WARES.iter().filter(|ware| ware.price > 0) {
        if shared.save.bought.len() < count && shared.save.buy(ware) {
            shared.save.choose(ware.skin);
        }
    }
}

#[test]
#[ignore]
fn both_a() {
    speak("en");
    let text = campaign(PHONE, &[31, 32, 33, 47, 34]);
    let mut shared = Shared::new(Some(&text));
    shared.now = week::SHOWN;
    keep(&shared, "0");
    let home: Vec<u32> = rules::galaxies()[..6].iter().flat_map(|one| one.planets.clone()).collect();
    all(&mut shared, |planet| home.contains(&planet.id));
    buys(&mut shared, 4);
    for number in [4_110_007, 5_220_012] {
        let free = Free::of(number).unwrap();
        shared.levels.push(free.level());
        assert!(begin(&mut shared, free.number(), false, false));
        let mut game = shared.save.playing.take().unwrap();
        run(&mut game, 1, 40);
        game.force(|state| state.winner = Some(PLAYER));
        shared.save.playing = Some(game);
        shared.save.win(&free.level());
    }
    assert!(shared.save.begin_try(shared.now));
    let mut game = shared.save.playing.take().unwrap();
    run(&mut game, 1, 40);
    shared.save.playing = Some(game);
    println!("TRIED {:?}", shared.save.end_try(shared.now));
    keep(&shared, "1");
    all(&mut shared, |planet| planet.id < 100 && planet.id != 46);
    buys(&mut shared, 9);
    keep(&shared, "2");
    all(&mut shared, |planet| planet.id != 46);
    buys(&mut shared, 14);
    keep(&shared, "3");
    println!("WIN 46 {:?}", win(&mut shared, 46, false, 30));
    buys(&mut shared, 16);
    one_sky(&mut shared, 5);
    keep(&shared, "4");
    for name in 1..=10 {
        while shared.save.sky < name {
            one_sky(&mut shared, 12);
        }
        one_sky(&mut shared, 4 + name as usize % 5);
        keep(&shared, &format!("sky{name}"));
    }
}

/// What the later one lacks of the earlier one.
fn lacks(before: &Save, after: &Save) -> Vec<String> {
    let mut all = Vec::new();
    let mut say = |is: bool, what: String| {
        if is {
            all.push(what);
        }
    };
    for (name, one, other) in
        [("best", &before.best, &after.best), ("hard", &before.hard, &after.hard), ("week", &before.weeks, &after.weeks)]
    {
        for (id, points) in one {
            say(other.get(id) < Some(points), format!("{name} {id} {points}, now {:?}", other.get(id)));
        }
    }
    for (id, state) in &before.won {
        say(after.won.get(id) != Some(state), format!("won {id} is another, {}", after.won.contains_key(id)));
    }
    for (name, one, other) in [("swift", &before.swift, &after.swift), ("intact", &before.intact, &after.intact), ("days", &before.days, &after.days), ("open", &before.open, &after.open)]
    {
        one.difference(other).for_each(|id| say(true, format!("{name} {id}")));
    }
    for (name, one, other) in [("heard", &before.heard, &after.heard), ("done", &before.done, &after.done)] {
        one.difference(other).for_each(|id| say(true, format!("{name} {id}")));
    }
    for (id, stand) in &before.favours {
        say(after.favours.get(id) < Some(stand), format!("favour {id} {stand}, now {:?}", after.favours.get(id)));
    }
    for (id, price) in &before.bought {
        say(after.bought.get(id) != Some(price), format!("bought {id} {price}, now {:?}", after.bought.get(id)));
    }
    for (id, times) in &before.counts {
        say(after.counts.get(id) < Some(times), format!("count {id} {times}, now {:?}", after.counts.get(id)));
    }
    for skill in before.found() {
        say(!after.found().contains(&skill), format!("skill {skill}"));
    }
    for word in before.given() {
        say(!after.given().contains(&word), format!("given {word}"));
    }
    say(before.sky > after.sky, format!("sky {}, now {}", before.sky, after.sky));
    say(before.coins() > after.coins(), format!("coins {}, now {}", before.coins(), after.coins()));
    all
}

const NAMES: [&str; 15] = [
    "0", "1", "2", "3", "4", "sky1", "sky2", "sky3", "sky4", "sky5", "sky6", "sky7", "sky8", "sky9", "sky10",
];

#[test]
#[ignore]
fn both_c() {
    speak("en");
    for name in NAMES {
        let before = Shared::new(Some(&get(&format!("a-{name}-local.txt")))).save;
        let back = Save::read(&get(&format!("b-{name}.txt")), &[]);
        let mut same = Shared::new(Some(&get(&format!("a-{name}-local.txt")))).save;
        same.meet(Save::read(&get(&format!("b-{name}.txt")), &[]));
        let mut fresh = Shared::new(None).save;
        fresh.meet(back);
        for (who, after) in [("same", &same), ("fresh", &fresh)] {
            let lost = lacks(&before, after);
            println!("BACK {name} {who}: lost {}, coins {} -> {}, purse {} -> {}, all {}, sky {}", lost.len(), before.coins(), after.coins(), before.purse(), after.purse(), after.all_coins(), after.sky);
            lost.iter().take(12).for_each(|what| println!("  LOST {what}"));
            let more = lacks(after, &before);
            println!("  MORE {}: {}", more.len(), more.iter().take(14).cloned().collect::<Vec<_>>().join(" | "));
            println!("  LATER {:?} {:?} {:?}", after.later.lines.len(), after.later.found, after.later.won.keys());
        }
        put(&format!("c-{name}.txt"), &fresh.to_string());
    }
    // The last planet after 1.5.0 had the save.
    let mut shared = Shared::new(Some(&get("c-3.txt")));
    println!("GIVEN {:?}", shared.save.given().contains(&"end"));
    println!("WIN 46 AFTER {:?}", win(&mut shared, 46, false, 30).gives);
    // Who writes last?
    for name in ["3", "sky10"] {
        let mut game = crate::Game::new(Some(&get(&format!("a-{name}-local.txt"))));
        game.join(&get(&format!("b-{name}.txt")));
        let now = game.progress();
        println!("WRITES {name} {}", now.is_some());
        put(&format!("d-{name}.txt"), &now.map_or(get(&format!("b-{name}.txt")), |now| now.text));
    }
}

#[test]
#[ignore]
fn both_e() {
    for name in ["3", "sky10"] {
        let mut game = crate::Game::new(Some(&get(&format!("a-{name}-local.txt"))));
        game.join(&get(&format!("b-{name}.txt")));
        game.join(&get(&format!("e-{name}.txt")));
        println!("WRITES AGAIN {name} {}", game.progress().is_some());
    }
}

const KEPT: [&str; 2] = ["2.0-sent.txt", "1.5-sent.txt"];

/// Only the lands of a few planets, one in fog and one where one holds out among them.
#[test]
#[ignore]
fn both_t() {
    for name in NAMES {
        let mut save = Save::read(&get(&format!("a-{name}.txt")), &[]);
        let with = |word: &str| save.won.iter().find(|(_, state)| state.to_string().contains(word)).map(|(id, _)| *id);
        let stay = [Some(31), Some(46), with("\nfog\n"), with("goal hold")];
        println!("STAY {stay:?}");
        save.won.retain(|id, _| stay.contains(&Some(*id)));
        put(&format!("t-{name}.txt"), &save.sent());
    }
    put(KEPT[0], &get("t-sky10.txt"));
}

#[test]
#[ignore]
fn both_g() {
    let [new, old] = KEPT.map(|name| Save::read(&get(name), &[]));
    let mut both = Save::read(&get(KEPT[0]), &[]);
    both.join(Save::read(&get(KEPT[1]), &[]));
    println!("KEPT coins {} {}, sky {} {}, same {}", new.coins(), old.coins(), new.sky, old.sky, both.progress() == old.progress());
    lacks(&new, &old).iter().for_each(|what| println!("  LOST {what}"));
    lacks(&old, &new).iter().for_each(|what| println!("  MORE {what}"));
}
