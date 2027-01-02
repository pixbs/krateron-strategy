//! Never to merge: what 1.5.0 kept opens as it was.

use std::fs;
use std::path::PathBuf;

use rules::{State, planets};

use crate::place::Shared;
use crate::save::Save;

fn read(name: &str) -> String {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/old");
    fs::read_to_string(folder.join(name)).unwrap()
}

fn state(text: &str) -> State {
    Save::read(&format!("map 2\nwon 31\n{text}.\n"), &[]).won.remove(&31).unwrap()
}

/// Free play has more skills now, by the word of 2.0.
fn plain(state: &State) -> String {
    state.to_string().lines().filter(|line| !line.starts_with("skills ")).map(|line| format!("{line}\n")).collect()
}

#[test]
fn what_1_5_kept_opens() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/old");
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .filter_map(|file| file.unwrap().file_name().into_string().ok()?.strip_suffix(".save").map(String::from))
        .collect();
    names.sort();
    let (mut same, mut wrong) = (0, 0);
    for name in &names {
        let shared = Shared::new(Some(&read(&format!("{name}.save"))));
        let before = state(&read(&format!("{name}.state")));
        match &shared.save.playing {
            None => {
                println!("{name}: NO MATCH");
                wrong += 1;
            }
            Some(game) if plain(game.state()) != plain(&before) => {
                println!("{name}: another state, {} commands kept, turn {} not {}", game.kept().len(), game.state().turn, before.turn);
                if wrong < 60 {
                    let (now, was) = (plain(game.state()), plain(&before));
                    now.lines().zip(was.lines()).filter(|(now, was)| now != was).take(4).for_each(|(now, was)| println!("   now {now}\n   was {was}"));
                }
                if false {
                    println!("{}\n--- was\n{before}", game.state());
                }
                wrong += 1;
            }
            Some(_) => same += 1,
        }
        if ["half", "all"].contains(&&**name) {
            let save = &shared.save;
            println!(
                "{name} now\ncoins {} purse {} best {:?} hard {:?} given {:?} found {:?} look {:?} home {:?} bought {:?} done {:?} counts {:?}\naside {}\nopen {:?}\n--- was\n{}",
                save.coins(), save.purse(), save.best, save.hard, save.given(), save.found(), save.look, save.home, save.bought,
                save.done, save.counts, save.aside.as_ref().map(|game| (game.level(), game.state().to_string())).is_some(),
                planets().iter().filter(|planet| save.is_open(planet)).map(|planet| planet.id).collect::<Vec<_>>(),
                read(&format!("{name}.told")),
            );
            assert_eq!(Save::read(&save.to_string(), &[]).to_string(), save.to_string());
        }
    }
    println!("{same} matches go on, {wrong} do not");
    assert_eq!(wrong, 0);
}
