//! Puts the file of each galaxy that `levels/map.txt` names into the game, so that a new one needs no line of code.

use std::path::Path;
use std::{env, fs, process};

fn main() {
    println!("cargo::rerun-if-changed=levels");
    let levels = env::current_dir().expect("the build has a folder").join("levels");
    let map = fs::read_to_string(levels.join("map.txt")).expect("the map is there");
    let mut list = String::new();
    let mut add = |line: usize, name: &str| {
        let path = levels.join(format!("{name}.txt"));
        if !Path::is_file(&path) {
            println!("cargo::error=crates/rules/levels/map.txt:{line}: there is no file `{name}.txt`");
            process::exit(1)
        }
        list += &format!("    ({name:?}, include_str!({path:?})),\n");
    };
    add(0, "map");
    for (line, words) in (1..).zip(map.lines()) {
        let mut words = words.split_whitespace();
        if let (Some("galaxy"), Some(name)) = (words.next(), words.next()) {
            add(line, name);
        }
    }
    let out = env::var("OUT_DIR").expect("cargo says where");
    fs::write(format!("{out}/files.rs"), format!("&[\n{list}]")).expect("the list can be written");
}
